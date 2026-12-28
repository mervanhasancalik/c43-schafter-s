//! PengVIn port of "Mercedes-AMG C43 -> Schafter S". Kagasaki made the original mod and the car.
//! The Windows installer writes the car into `levels.rpf`; this serves the same bytes when the game
//! reads them and leaves the file alone. Either every block is served or none.

pub mod pack;

use pengvin_mod::{Host, LogLevel, NativeMod, declare_mod};
use std::fs::{self, File};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// The car, as Kagasaki released it (v1.14).
const CAR: &[u8] = include_bytes!("../data/c43-mod.dat");
/// PE timestamp of game version 1.0.2.1.
const BUILD: u32 = 0x6af7_83d4;
const LOGOS: &str = "real-car-logos";
/// The one Real Car Logos file that repacks the Schafter S, and so cannot be mixed with this car.
const LOGOS_FILE: &str = "carswap/marques_sedan.carpatch";

struct C43 {
    host: Host,
    /// What went wrong, shown once the player is in the game.
    problem: Option<String>,
    told: AtomicBool,
}

impl NativeMod for C43 {
    fn init(host: Host) -> Result<Self, String> {
        let problem = match load(host) {
            Ok(count) => {
                host.log(LogLevel::Info, &format!("ready: {count} blocks served from memory, no game file changed"));
                None
            }
            Err(why) => {
                host.log(LogLevel::Error, &format!("car not loaded, the stock Schafter S stays: {why}"));
                Some(why)
            }
        };
        Ok(Self { host, problem, told: AtomicBool::new(false) })
    }

    fn tick(&self, _frame: u32, _dt: f64, player_ready: bool) {
        if let Some(why) = &self.problem
            && player_ready
            && !self.told.swap(true, Ordering::Relaxed)
        {
            self.host.toast(&format!("C43 not loaded: {why}"), 12_000);
        }
    }
}

fn load(host: Host) -> Result<usize, String> {
    if host.title_timestamp() != BUILD {
        return Err("this needs game version 1.0.2.1".into());
    }
    let data_dir = Path::new(host.data_dir());
    if logos_conflict(data_dir) {
        return Err(format!(
            "Real Car Logos also changes the Schafter S. Turn it off, or move its {LOGOS_FILE} away (see README)"
        ));
    }
    let blocks = pack::parse(CAR)?;

    let archive = Path::new(host.title_dir()).join("levels.rpf");
    let archive = File::open(&archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    pack::check_archive(&archive, &blocks)?;

    // The host copies the bytes.
    let world = host.world();
    let mut handles = Vec::with_capacity(blocks.len());
    for block in &blocks {
        let Some(handle) = world.register_vfs_override("levels.rpf", block.offset, block.data) else {
            for handle in handles {
                world.unregister_vfs_override(handle);
            }
            return Err("PengVIn refused a file override".into());
        };
        handles.push(handle);
    }
    Ok(handles.len())
}

/// Whether Real Car Logos is installed, switched on and has its sedan file. `data_dir` is
/// `<mods>/.pengvin/data/<this mod>`.
pub fn logos_conflict(data_dir: &Path) -> bool {
    let Some(data) = data_dir.parent() else { return false };
    let Some(state_dir) = data.parent() else { return false };
    let Some(mods) = state_dir.parent() else { return false };
    if !data.join(LOGOS).join(LOGOS_FILE).is_file() || !mods.join(LOGOS).is_dir() {
        return false;
    }
    let state = fs::read_to_string(state_dir.join("state.toml")).unwrap_or_default();
    // Without a line of its own the logo mod may be on by default, so only a clear "false" is off.
    !state.lines().any(|line| {
        line.split_once('=')
            .is_some_and(|(k, v)| k.trim().trim_matches('"') == LOGOS && v.trim() == "false")
    })
}

declare_mod!(C43);
