# tauri-uiicons

Tauri plugin that embeds a chosen set of SVG icons and serves them to a `<ui-icon>` element.

Icon selection, download, and packing are done by the [`uiicons`](https://crates.io/crates/uiicons) crate. This plugin registers a custom protocol and injects the element. It does not vendor icon artwork.

## Install

```toml
[build-dependencies]
tauri-uiicons = { version = "0.2", features = ["build"] }

[dependencies]
tauri-uiicons = "0.2"
```

Put the `build` feature on the **build-dependency** only. That keeps the downloader out of the application binary.

## Select icons

`uiicons.json` at the application root (this file is yours; the build does not create one):

```json
{
  "$schema": ".uiicons/uiicons.schema.json",
  "component": {
    "name": "ui-icon",
    "icon": "home",
    "size": "24px",
    "color": "stroke"
  },
  "icons": {
    "home": { "source": "lucide", "icon": "home" },
    "brand_debian": { "source": "simple-icons", "icon": "debian" },
    "activity": { "source": "feather", "icon": "activity" },
    "act_accessible": {
      "source": "google",
      "icon": "action/accessible",
      "kind": "sharp"
    }
  }
}
```

`color` is the CSS mode (`stroke`, `fill`, or `none`), not a provider style. `kind` inside `component` means the same thing. `kind` on an icon selects the provider style (`outline`, `filled`, `bold`, ...).

Provider ids ignore dashes, underscores, and case, so `simple-icons` and `simpleicons` are the same source. Names, kinds, and licenses are documented by `uiicons`.

### 0.1 config

0.1 used `tauri-plugin-icons.json` and folded the style into `source`. 0.2 uses `uiicons.json`:

| 0.1 `source` | 0.2 |
| --- | --- |
| `tabler-outline` | `"source": "tabler", "kind": "outline"` |
| `tabler-filled` | `"source": "tabler", "kind": "filled"` |
| `md` / `md-outline` / `md-round` / `md-sharp` | `"source": "google"` plus `kind` `filled`, `outlined`, `round`, or `sharp` |
| `heroicons-solid` | `"source": "heroicons", "kind": "solid"` |
| `phosphor-bold` | `"source": "phosphor", "kind": "bold"` |

The icon's `name` is now the JSON key.

## Build

`build.rs`:

```rust
fn main() {
    if let Err(err) = tauri_uiicons::build() {
        eprintln!("{err}");
        std::process::exit(1);
    }
    tauri_build::build();
}
```

`tauri_uiicons::build()` calls `uiicons::build()`. Missing SVGs are downloaded into `.uiicons/cache`. A cache that already matches the config does not open a socket. Refresh explicitly with `uiicons-update` from the `uiicons` crate, or `tauri_uiicons::update()` (same `build` feature).

## Runtime

```rust
fn main() {
    tauri::Builder::default()
        .plugin(tauri_uiicons::init!())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

`init!` must be expanded in the package whose `build.rs` called `build()`. It loads the pack `uiicons` wrote and the element script generated from the `component` block.

```html
<ui-icon name="home"></ui-icon>
<ui-icon name="brand_debian" color="fill" size="32px"></ui-icon>
<ui-icon name="act_accessible"></ui-icon>
```

The element fetches `uiicons://` (via Tauri's `convertFileSrc`). Aliases and provider-qualified names resolve to the same bytes:

```html
<ui-icon name="lucide:house"></ui-icon>
```

To embed a pack you built yourself, call `tauri_uiicons::init(icons)` with an [`uiicons::EmbeddedIcons`](https://docs.rs/uiicons/latest/uiicons/struct.EmbeddedIcons.html).

## License

The crate is MIT OR Apache-2.0. Icon artwork is not part of that license. Read the `uiicons` `LICENSES.md` before redistributing SVGs.
