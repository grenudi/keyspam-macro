//! The §7 backend seam. Every arm returns the same `InputBackend` shape, so
//! swapping or adding a backend never reaches the engine.

use domain::InputBackend;

use crate::config::BackendChoice;

pub fn select_input_backend(
    choice: BackendChoice,
) -> Result<InputBackend, Box<dyn std::error::Error>> {
    let backend = match choice {
        BackendChoice::Null => adapter_input_null::open(),
        // BackendChoice::Uinput     => adapter_input_linux::open()?,
        // BackendChoice::SendInput  => adapter_input_windows::open()?,
        // BackendChoice::HardwareHid => plugin_backend::load(...)?,   // out-of-tree, optional
    };
    Ok(backend)
}
