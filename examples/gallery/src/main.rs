//! `cargo run -p gallery` opens the window; `cargo run -p gallery -- shot`
//! renders `goldens/` without one.

#[cfg(not(target_arch = "wasm32"))]
use gallery::main;

/// The web build is the library's `mount`; it has no command line.
#[cfg(target_arch = "wasm32")]
fn main() {}
