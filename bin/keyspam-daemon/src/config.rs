//! Where settings come from. First approximation: hardcoded defaults. Later this
//! reads a config file — with serde/TOML in an adapter, never in `domain`.

use std::path::PathBuf;

pub struct Config {
    pub backend: BackendChoice,
    pub profiles_dir: PathBuf,
}

/// Which input backend to run. Real per-OS and anti-cheat backends (§7) become
/// additional variants here.
#[derive(Clone, Copy)]
pub enum BackendChoice {
    Null,
    // Uinput, SendInput, CoreGraphics, HardwareHid, ...
}

impl Config {
    pub fn load_from_default_location() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            backend: BackendChoice::Null,
            profiles_dir: PathBuf::from("./profiles"),
        })
    }
}
