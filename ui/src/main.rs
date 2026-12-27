#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod desktop;

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn main() {
    desktop::run();
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
fn main() {}
