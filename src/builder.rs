//! Build-script entry. Downloads and packs icons through [`uiicons`], then
//! writes the `<ui-icon>` script next to that pack.

use std::path::{Path, PathBuf};

use crate::script::{self, ComponentOptions, ScriptError};

/// Embed the icons selected by `uiicons.json` and write the element script.
///
/// Call this from the application's `build.rs`, before `tauri_build::build()`.
/// A missing `uiicons.json` embeds an empty pack and the default `<ui-icon>`
/// element. When the file lists icons, `uiicons` downloads any that are not
/// cached yet. A cache that already matches does not open a socket.
///
/// The application then registers the plugin with [`crate::init!`].
///
/// # Errors
///
/// Returns the `uiicons` build error when the config or a cached SVG is
/// unusable, or when the `component` block names an invalid element or color.
pub fn build() -> Result<(), uiicons::Error> {
    uiicons::build()?;
    write_component_script()?;
    Ok(())
}

fn write_component_script() -> Result<(), uiicons::Error> {
    let manifest = env_path("CARGO_MANIFEST_DIR")?;
    let out_dir = env_path("OUT_DIR")?;
    let config_path = match std::env::var_os("UIICONS_CONFIG") {
        Some(path) => PathBuf::from(path),
        None => manifest.join("uiicons.json"),
    };
    println!("cargo:rerun-if-changed={}", display(&config_path));

    let options = read_component(&config_path)?;
    let script = script::render(&options).map_err(script_error)?;
    let path = out_dir.join("tauri-uiicons").join("element.js");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| io_error(parent, source))?;
    }
    std::fs::write(&path, script).map_err(|source| io_error(&path, source))?;
    println!("cargo:rustc-env=TAURI_UIICONS_JS={}", display(&path));
    Ok(())
}

fn read_component(path: &Path) -> Result<ComponentOptions, uiicons::Error> {
    if !path.is_file() {
        return Ok(ComponentOptions::default());
    }
    let text = std::fs::read_to_string(path).map_err(|source| io_error(path, source))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|source| uiicons::BuildError::Config {
            path: path.to_path_buf(),
            source,
        })?;
    let Some(component) = value.get("component").filter(|value| !value.is_null()) else {
        return Ok(ComponentOptions::default());
    };
    if !component.is_object() {
        return Err(script_error(ScriptError::ElementName {
            name: "component".into(),
        }));
    }
    parse_component(component).map_err(script_error)
}

fn parse_component(value: &serde_json::Value) -> Result<ComponentOptions, ScriptError> {
    let mut options = ComponentOptions::default();
    if let Some(name) = string_field(value, "name") {
        options.name = name;
    }
    if let Some(icon) = string_field(value, "icon") {
        options.icon = icon;
    }
    if let Some(size) = string_field(value, "size") {
        options.size = size;
    }
    if let Some(color) = string_field(value, "color").or_else(|| string_field(value, "kind")) {
        options.color = color;
    }
    script::render(&options)?;
    Ok(options)
}

fn string_field(value: &serde_json::Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
}

fn script_error(err: ScriptError) -> uiicons::Error {
    match err {
        ScriptError::ElementName { name } => uiicons::BuildError::ElementName { name }.into(),
        ScriptError::ComponentColor { color } => {
            uiicons::BuildError::ComponentColor { color }.into()
        }
    }
}

fn env_path(name: &'static str) -> Result<PathBuf, uiicons::Error> {
    std::env::var(name)
        .map(PathBuf::from)
        .map_err(|source| uiicons::BuildError::Env { name, source }.into())
}

fn io_error(path: &Path, source: std::io::Error) -> uiicons::Error {
    uiicons::Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn display(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_block_overrides_defaults() {
        let value = serde_json::json!({
            "name": "app-icon",
            "icon": "shield",
            "size": "20px",
            "kind": "fill"
        });
        let options = parse_component(&value).expect("component");
        assert_eq!(options.name, "app-icon");
        assert_eq!(options.icon, "shield");
        assert_eq!(options.size, "20px");
        assert_eq!(options.color, "fill");
        let script = script::render(&options).expect("script");
        assert!(script.contains("customElements.define(\"app-icon\""));
        assert!(script.contains("\"shield\""));
        assert!(script.contains("\"fill\""));
    }

    #[test]
    fn missing_component_keeps_defaults() {
        let text = r#"{"icons":{"home":{"source":"lucide","icon":"home"}}}"#;
        let value: serde_json::Value = serde_json::from_str(text).unwrap();
        assert!(value.get("component").is_none());
        let options = ComponentOptions::default();
        assert_eq!(options.name, "ui-icon");
    }
}
