

<div align="center">

<img src="assets/hero.png" alt="tauri-uiicons. Pick the SVGs. Stamp them into the binary. Use them as elements." width="920">

[![version](https://img.shields.io/badge/version-0.2.0-1c1915?style=for-the-badge)](https://crates.io/crates/tauri-uiicons)
[![tauri](https://img.shields.io/badge/tauri-2.13-1c1915?style=for-the-badge&logo=tauri&logoColor=24C8DB)](https://v2.tauri.app)
[![uiicons](https://img.shields.io/badge/uiicons-0.1-1c1915?style=for-the-badge)](https://crates.io/crates/uiicons)
[![docs](https://img.shields.io/badge/docs.rs-reference-1c1915?style=for-the-badge)](https://docs.rs/tauri-uiicons)
[![license](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1c1915?style=for-the-badge)](LICENSE)

</div>

## Use it

```toml
[build-dependencies]
tauri-uiicons = { version = "0.2", features = ["build"] }

[dependencies]
tauri-uiicons = "0.2"
```

`build` stays on the build-dependency, so the downloader never lands in the app binary.

```json
{
  "$schema": ".uiicons/uiicons.schema.json",
  "component": { "name": "ui-icon", "icon": "home", "size": "24px", "color": "stroke" },
  "icons": {
    "home":          { "source": "lucide",       "icon": "home" },
    "brand_debian":  { "source": "simple-icons", "icon": "debian" },
    "activity":      { "source": "feather",      "icon": "activity" },
    "bolt":          { "source": "phosphor",     "icon": "lightning", "kind": "bold" },
    "shield":        { "source": "heroicons",    "icon": "shield-check", "kind": "solid" },
    "act_accessible":{ "source": "google",       "icon": "action/accessible", "kind": "sharp" }
  }
}
```

`kind` on an icon is the set (`outline`, `filled`, `bold`, `solid`, `sharp`). `color` on `component` is only `stroke`, `fill`, or `none`.

```rust
// build.rs
fn main() {
    if let Err(err) = tauri_uiicons::build() {
        eprintln!("{err}");
        std::process::exit(1);
    }
    tauri_build::build();
}
```

```rust
// src/main.rs
fn main() {
    tauri::Builder::default()
        .plugin(tauri_uiicons::init!())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

```html
<ui-icon name="home"></ui-icon>
<ui-icon name="bolt" size="20px"></ui-icon>
<ui-icon name="shield" color="fill" size="32px"></ui-icon>
<ui-icon name="brand_debian" color="fill"></ui-icon>
<ui-icon name="act_accessible"></ui-icon>

<!-- same bytes as home -->
<ui-icon name="lucide:house"></ui-icon>
```

## Again, offline

A matching `.uiicons/cache` does not open a socket. Force a refresh, then pack:

```rust
tauri_uiicons::update()?;
tauri_uiicons::build()?;
```

## From 0.1

The frontend name is the JSON key. The style moved into `kind`.

| was | now |
| --- | --- |
| `"source": "tabler-outline"` | `"source": "tabler", "kind": "outline"` |
| `"source": "tabler-filled"` | `"source": "tabler", "kind": "filled"` |
| `"source": "md-sharp"` | `"source": "google", "kind": "sharp"` |
| `"source": "heroicons-solid"` | `"source": "heroicons", "kind": "solid"` |
| `"source": "phosphor-bold"` | `"source": "phosphor", "kind": "bold"` |

```rust
// was
.plugin(tauri_uiicons::init(include_bytes!("../gen/uiicons.bin")))

// now
.plugin(tauri_uiicons::init!())
```

## License

MIT OR Apache-2.0. The SVGs keep their own licenses. See [uiicons `LICENSES.md`](https://github.com/p1mo/uiicons/blob/main/LICENSES.md).
