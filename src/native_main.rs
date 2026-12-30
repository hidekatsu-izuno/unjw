#![deny(unsafe_op_in_unsafe_fn, unused_unsafe)]
//! Only the app-specific data and selected entry points are linked per deployment.
#![cfg_attr(all(windows, unjw_desktop), windows_subsystem = "windows")]

#[cfg(unjw_image)]
fn main() -> std::process::ExitCode {
    use unjw::Application;

    // SAFETY: The native builder provides immutable bytes produced by its
    // matching Wasmtime engine. No run-time input can select a different image.
    static APP: Application = unsafe {
        Application::new(
            include_bytes!(env!("UNJW_NATIVE_METADATA")),
            include_bytes!(env!("UNJW_NATIVE_CODE")),
            include_bytes!(env!("UNJW_NATIVE_SELECTION")),
        )
    };
    APP.run()
}

#[cfg(not(unjw_image))]
fn main() -> std::process::ExitCode {
    eprintln!("Use unjw native to build an application.");
    std::process::ExitCode::FAILURE
}
