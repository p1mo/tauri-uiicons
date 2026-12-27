use std::sync::Arc;

use tauri::http::{header, Response, StatusCode};
use tauri::plugin::{Builder as PluginBuilder, TauriPlugin};
use tauri::Runtime;
use uiicons::EmbeddedIcons;

use crate::lookup::{bytes_for, NOT_FOUND_SVG};
use crate::script::{self, ComponentOptions};

/// Decode a pack produced by `build` (enable the `build` feature in `build.rs`).
///
/// # Panics
///
/// Panics if `bytes` is not an `uiicons` pack. [`crate::init!`] uses this after
/// a successful build. Prefer [`EmbeddedIcons::try_load`] for any other source.
#[must_use]
pub fn load(bytes: &[u8]) -> EmbeddedIcons {
    EmbeddedIcons::load(bytes)
}

/// Register the plugin with the default `<ui-icon>` element.
///
/// `icons` is the pack from [`load`] or from [`uiicons::IconPackBuilder`].
/// The element reads SVGs from the `uiicons` custom protocol.
pub fn init<R: Runtime>(icons: EmbeddedIcons) -> TauriPlugin<R> {
    let script = script::render(&ComponentOptions::default()).expect("default element script");
    init_with(icons, script)
}

/// [`init`] with an element script already rendered from `uiicons.json`.
///
/// `init!` passes the script written by `build`.
pub fn init_with<R: Runtime>(icons: EmbeddedIcons, script: impl Into<String>) -> TauriPlugin<R> {
    let icons = Arc::new(icons);
    PluginBuilder::<R>::new("uiicons")
        .js_init_script(script.into())
        .register_uri_scheme_protocol("uiicons", move |_app, request| {
            let path = request.uri().path();
            match bytes_for(&icons, path) {
                Some(svg) => svg_response(StatusCode::OK, svg.to_vec()),
                None => svg_response(StatusCode::NOT_FOUND, NOT_FOUND_SVG.to_vec()),
            }
        })
        .build()
}

fn svg_response(status: StatusCode, data: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "image/svg+xml")
        .header("Access-Control-Allow-Origin", "*")
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .header("X-Content-Type-Options", "nosniff")
        .body(data)
        .expect("svg response")
}
