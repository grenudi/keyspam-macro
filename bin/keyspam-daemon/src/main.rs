//! Composition root: the one place that knows every concrete adapter and wires
//! them into the engine's ports. Read it top to bottom — it's a manifest of what
//! plugs into what. All the ceremony lives in `config` and `wiring` below it.

mod config;
mod wiring;

use adapter_persistence_file::FileProfileStore;
use adapter_scheduler_std::StdClock;
use domain::Engine;

use config::Config;
use wiring::select_input_backend;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load_from_default_location()?;
    let backend = select_input_backend(config.backend)?;

    let mut engine = Engine::builder()
        .reading_input_from(backend.source)
        .injecting_output_through(backend.sink)
        .storing_profiles_in(FileProfileStore::in_directory(config.profiles_dir))
        .scheduled_by(StdClock::new())
        .build(); // ← won't compile if any required port above is missing

    engine.load_active_profile()?;
    engine.run_until_shutdown()?;
    Ok(())
}
