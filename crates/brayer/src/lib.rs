//! Native UI for Rust: a retained DOM, CSS and a GPU renderer, without a web
//! view.
//!
//! The one crate an app depends on. The framework's own crates stay behind
//! these modules, so apps never name them.
//!
//! `#[brayer::app]` needs the paths of the runtime and the harness:
//! `crate = brayer::window, harness_crate = brayer::harness`.

pub use brayer_base as base;
#[cfg(not(target_arch = "wasm32"))]
pub use stencil_harness as harness;
pub use stencil_icons as icons;
pub use stencil_kit as kit;
#[cfg(target_os = "android")]
pub use stencil_platform::android;
pub use stencil_theme_geist as theme;
pub use stencil_ui::{self as ui, css, sheet, ui};
pub use stencil_window::{self as window, prelude, prelude::app};
