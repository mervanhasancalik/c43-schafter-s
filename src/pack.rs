//! The original mod's `c43-mod.dat`: replacement blocks for `levels.rpf`, each the same size as
//! the block it replaces, with SHA-256 hashes of the stock and the new bytes.

use sha2::{Digest, Sha256};
use std::fs::File;
use std::os::unix::fs::FileExt;

pub const ARCHIVE_SIZE: u64 = 76_155_065_056;
const MAGIC: &[u8] = b"C43MOD01";
const MAX_BLOCK: usize = 8_000_000;
const MAX_BLOCKS: usize = 4096;

pub struct Block<'a> {
    pub offset: u64,
    pub stock_hash: [u8; 32],
    pub new_hash: [u8; 32],
    pub data: &'a [u8],
}

fn take<'a>(rest: &mut &'a [u8], n: usize) -> Result<&'a [u8], String> {
    let (head, tail) = rest.split_at_checked(n).ok_or("c43-mod.dat is cut short")?;
    *rest = tail;
    Ok(head)
}

fn array<const N: usize>(rest: &mut &[u8]) -> Result<[u8; N], String> {
    Ok(take(rest, N)?.try_into().expect("N bytes"))
}

/// Reads every block and checks its range and its hash. Bytes after the last block are the
/// author's release note and are ignored.
pub fn parse(file: &[u8]) -> Result<Vec<Block<'_>>, String> {
    let mut rest = file;
    if take(&mut rest, MAGIC.len())? != MAGIC {
        return Err("c43-mod.dat is not a C43 car file".into());
    }
    let count = u32::from_le_bytes(array(&mut rest)?) as usize;
    if !(1..=MAX_BLOCKS).contains(&count) {
        return Err(format!("c43-mod.dat names {count} blocks"));
    }
    let mut blocks = Vec::with_capacity(count);
    for i in 0..count {
        let offset = u64::from_le_bytes(array(&mut rest)?);
        let size = u32::from_le_bytes(array(&mut rest)?) as usize;
        let inside = offset.checked_add(size as u64).is_some_and(|end| end <= ARCHIVE_SIZE);
        if !(1..=MAX_BLOCK).contains(&size) || !inside {
            return Err(format!("c43-mod.dat: block {i} is out of range"));
        }
        let stock_hash = array(&mut rest)?;
        let new_hash = array(&mut rest)?;
        let data = take(&mut rest, size)?;
        if hash(data) != new_hash {
            return Err(format!("c43-mod.dat: block {i} is damaged"));
        }
        blocks.push(Block { offset, stock_hash, new_hash, data });
    }
    blocks.sort_by_key(|b| b.offset);
    if blocks.windows(2).any(|w| w[0].offset + w[0].data.len() as u64 > w[1].offset) {
        return Err("c43-mod.dat: blocks overlap".into());
    }
    Ok(blocks)
}

/// Reads (never writes) the archive and checks that it holds the stock car, or this very mod
/// already installed on disk by the Windows installer.
pub fn check_archive(archive: &File, blocks: &[Block<'_>]) -> Result<(), String> {
    let len = archive.metadata().map_err(|e| format!("levels.rpf: {e}"))?.len();
    if len != ARCHIVE_SIZE {
        return Err(format!("levels.rpf is {len} bytes, not the {ARCHIVE_SIZE} of game version 1.0.2.1"));
    }
    let mut buf = Vec::new();
    for block in blocks {
        buf.resize(block.data.len(), 0);
        archive
            .read_exact_at(&mut buf, block.offset)
            .map_err(|e| format!("levels.rpf at {}: {e}", block.offset))?;
        let found = hash(&buf);
        if found != block.stock_hash && found != block.new_hash {
            return Err(format!(
                "levels.rpf was changed on disk by another mod (at {}); restore the original file first",
                block.offset
            ));
        }
    }
    Ok(())
}

fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
