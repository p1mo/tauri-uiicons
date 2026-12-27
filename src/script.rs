/// Defaults copied into the generated `<ui-icon>` element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentOptions {
    /// Custom element name. Must be lowercase and contain a hyphen.
    pub name: String,
    /// Default `name` attribute.
    pub icon: String,
    /// CSS size, for example `24px`.
    pub size: String,
    /// `stroke`, `fill`, or `none`.
    pub color: String,
}

impl Default for ComponentOptions {
    fn default() -> Self {
        Self {
            name: "ui-icon".into(),
            icon: "home".into(),
            size: "24px".into(),
            color: "stroke".into(),
        }
    }
}

/// Why a component block could not be turned into a script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptError {
    /// Custom element names must be lowercase and contain a hyphen.
    ElementName { name: String },
    /// Color must be `stroke`, `fill`, or `none`.
    ComponentColor { color: String },
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ElementName { name } => write!(
                f,
                "custom element name `{name}` must be lowercase and contain a hyphen"
            ),
            Self::ComponentColor { color } => {
                write!(
                    f,
                    "component color `{color}` must be `stroke`, `fill`, or `none`"
                )
            }
        }
    }
}

impl std::error::Error for ScriptError {}

const TEMPLATE: &str = include_str!("../components/element.js");

/// Fill the element template. Values are escaped for a JavaScript string.
pub fn render(options: &ComponentOptions) -> Result<String, ScriptError> {
    let name = element_name(&options.name)?;
    let color = color_mode(&options.color)?;
    let script = TEMPLATE
        .replace("__ELEMENT__", &name)
        .replace("__DEFAULT_NAME__", &js_string(&options.icon))
        .replace("__DEFAULT_SIZE__", &js_string(&options.size))
        .replace("__DEFAULT_COLOR__", &color);
    debug_assert!(!script.contains("__ELEMENT__"));
    debug_assert!(!script.contains("__DEFAULT_"));
    Ok(script)
}

fn element_name(name: &str) -> Result<String, ScriptError> {
    let name = name.trim().to_ascii_lowercase();
    let ok = name.contains('-')
        && name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(name)
    } else {
        Err(ScriptError::ElementName { name })
    }
}

fn color_mode(color: &str) -> Result<String, ScriptError> {
    let color = color.trim().to_ascii_lowercase();
    if matches!(color.as_str(), "stroke" | "fill" | "none") {
        Ok(color)
    } else {
        Err(ScriptError::ComponentColor { color })
    }
}

fn js_string(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('<', "\\u003c")
        .replace(['\n', '\r'], "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_substitutes_defaults() {
        let script = render(&ComponentOptions::default()).expect("script");
        assert!(script.contains("customElements.define(\"ui-icon\""));
        assert!(script.contains("\"home\""));
        assert!(script.contains("\"24px\""));
        assert!(script.contains("\"stroke\""));
        assert!(script.contains("convertFileSrc"));
        assert!(!script.contains("__ELEMENT__"));
        assert!(!script.contains("__DEFAULT_"));
    }

    #[test]
    fn rejects_bad_element_names_and_colors() {
        let mut options = ComponentOptions::default();
        options.name = "Icon".into();
        assert!(matches!(
            render(&options),
            Err(ScriptError::ElementName { .. })
        ));
        options.name = "ui-icon".into();
        options.color = "rainbow".into();
        assert!(matches!(
            render(&options),
            Err(ScriptError::ComponentColor { .. })
        ));
    }
}
