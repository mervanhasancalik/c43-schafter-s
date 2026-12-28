use c43_schafter_s::{logos_conflict, pack};
use sha2::{Digest, Sha256};
use std::fs;

fn file(blocks: &[(u64, &[u8])]) -> Vec<u8> {
    let mut out = b"C43MOD01".to_vec();
    out.extend((blocks.len() as u32).to_le_bytes());
    for (offset, data) in blocks {
        out.extend(offset.to_le_bytes());
        out.extend((data.len() as u32).to_le_bytes());
        out.extend([0; 32]);
        out.extend(Sha256::digest(data));
        out.extend(*data);
    }
    out
}

#[test]
fn reads_blocks_and_refuses_damaged_files() {
    let mut good = file(&[(64, b"later"), (16, b"first")]);
    good.extend(b"\r\nrelease note");
    let blocks = pack::parse(&good).unwrap();
    assert_eq!(blocks.iter().map(|b| (b.offset, b.data)).collect::<Vec<_>>(), [(16, &b"first"[..]), (64, b"later")]);

    assert!(pack::parse(b"").is_err(), "empty");
    assert!(pack::parse(b"NOTACAR0\x01\0\0\0").is_err(), "another file");
    let whole = file(&[(16, b"first")]);
    for cut in 0..whole.len() {
        assert!(pack::parse(&whole[..cut]).is_err(), "cut at {cut}");
    }
    let mut flipped = whole.clone();
    *flipped.last_mut().unwrap() ^= 1;
    assert!(pack::parse(&flipped).is_err(), "damaged");
    assert!(pack::parse(&file(&[(16, b"first"), (18, b"x")])).is_err(), "overlap");
    assert!(pack::parse(&file(&[(u64::MAX, b"x")])).is_err(), "past the archive");
}

#[test]
fn sees_real_car_logos_only_when_it_is_on_with_its_sedan_file() {
    let mods = std::env::temp_dir().join(format!("c43-test-{}", std::process::id()));
    let state = mods.join(".pengvin");
    let ours = state.join("data/c43-schafter-s");
    let swap = state.join("data/real-car-logos/carswap");
    for dir in [&ours, &swap, &mods.join("real-car-logos")] {
        fs::create_dir_all(dir).unwrap();
    }
    let set = |on: bool| fs::write(state.join("state.toml"), format!("[enabled]\nreal-car-logos = {on}\n")).unwrap();
    set(true);
    assert!(!logos_conflict(&ours), "no sedan file");
    fs::write(swap.join("marques_sedan.carpatch"), b"x").unwrap();
    assert!(logos_conflict(&ours), "on");
    set(false);
    assert!(!logos_conflict(&ours), "off");
    fs::remove_dir_all(&mods).unwrap();
}

/// Against the real files: `C43_LEVELS=.../levels.rpf cargo test --release -- --ignored`.
/// Opens the archive read-only, and inflates every block with the decompressor PengVIn uses.
#[test]
#[ignore = "needs the game"]
fn every_real_block_inflates_to_the_stock_size() {
    use std::os::unix::fs::FileExt;
    let dat = fs::read("data/c43-mod.dat").unwrap();
    let levels = fs::File::open(std::env::var("C43_LEVELS").unwrap()).unwrap();
    let blocks = pack::parse(&dat).unwrap();
    pack::check_archive(&levels, &blocks).unwrap();
    let mut d = libdeflater::Decompressor::new();
    let mut inflate = |bytes: &[u8]| {
        let mut out = vec![0; 32 << 20];
        d.zlib_decompress(bytes, &mut out).unwrap()
    };
    for b in &blocks {
        let mut stock = vec![0; b.data.len()];
        levels.read_exact_at(&mut stock, b.offset).unwrap();
        assert_eq!(inflate(b.data), inflate(&stock), "block at {}", b.offset);
    }
    println!("{} blocks", blocks.len());
}
