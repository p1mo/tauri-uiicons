//! Tauri plugin that embeds SVG icons with [`uiicons`] and serves them to a
//! `<ui-icon>` element.
//!
//! Icons are selected in the application's `uiicons.json`. `build` (feature
//! `build`) asks `uiicons` to download and pack those files. At runtime the
//! plugin serves the pack on the `uiicons` custom protocol and registers the
//! custom element.
//!
//! # Example
//!
//! `build.rs`:
//!
//! ```ignore
//! fn main() {
//!     if let Err(err) = tauri_uiicons::build() {
//!         eprintln!("{err}");
//!         std::process::exit(1);
//!     }
//!     tauri_build::build();
//! }
//! ```
//!
//! Application setup:
//!
//! ```ignore
//! tauri::Builder::default()
//!     .plugin(tauri_uiicons::init!())
//!     .run(tauri::generate_context!())
//!     .expect("error while running tauri application");
//! ```

mod lookup;
mod plugin;
mod script;

#[cfg(feature = "build")]
mod builder;

pub use plugin::{init, init_with, load};
pub use uiicons::{EmbeddedIcons, Error, LookupError};

#[cfg(feature = "build")]
pub use builder::build;
#[cfg(feature = "build")]
pub use uiicons::{update, update_with, UpdateOptions, UpdateReport};

/// Register the plugin using the pack and element script produced by `build`.
///
/// Expand this in the package whose `build.rs` calls `build` (the `build`
/// feature). The pack path is published as `UIICONS_BIN` and the element
/// script as `TAURI_UIICONS_JS`.
#[macro_export]
macro_rules! init {
    () => {
        $crate::init_with(
            $crate::load(include_bytes!(env!("UIICONS_BIN"))),
            include_str!(env!("TAURI_UIICONS_JS")),
        )
    };
}
