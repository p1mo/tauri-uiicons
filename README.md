<div align="center">

<svg xmlns="http://www.w3.org/2000/svg" width="100%" viewBox="0 0 960 312" role="img" aria-labelledby="heroTitle heroDesc">
  <title id="heroTitle">tauri-uiicons</title>
  <desc id="heroDesc">Letterpress card. Four stamped icons and a ui-icon element.</desc>
  <rect width="960" height="312" rx="28" fill="#f3ecdf"/>
  <rect x="18" y="18" width="924" height="276" rx="18" fill="none" stroke="#1c1915" stroke-width="1.5"/>
  <path d="M36 52H58M36 52V74M924 52H902M924 52V74M36 260H58M36 260V238M924 260H902M924 260V238" fill="none" stroke="#1c1915" stroke-width="1.5"/>
  <text x="480" y="78" text-anchor="middle" fill="#1c1915" font-family="Palatino, Georgia, serif" font-size="46" font-weight="700">tauri-uiicons</text>
  <text x="480" y="108" text-anchor="middle" fill="#5c5348" font-family="Palatino, Georgia, serif" font-size="16">Pick the SVGs. Stamp them into the binary. Use them as elements.</text>

  <g transform="translate(232,132)">
    <rect width="78" height="78" rx="12" fill="#1c1915"/>
    <path d="M22 40 L39 26 L56 40 V58 H46 V46 H32 V58 H22 Z" fill="none" stroke="#f3ecdf" stroke-width="2.2" stroke-linejoin="round"/>
  </g>
  <g transform="translate(338,132)">
    <rect width="78" height="78" rx="12" fill="#1c1915"/>
    <path d="M43 24 L28 44 H38 L34 60 L52 38 H41 Z" fill="#f3ecdf"/>
  </g>
  <g transform="translate(444,132)">
    <rect width="78" height="78" rx="12" fill="#d8432a"/>
    <path d="M39 26 L54 32 V44 C54 54 47 60 39 62 C31 60 24 54 24 44 V32 Z" fill="#f3ecdf"/>
  </g>
  <g transform="translate(550,132)">
    <rect width="78" height="78" rx="12" fill="#1c1915"/>
    <circle cx="39" cy="41" r="16" fill="none" stroke="#f3ecdf" stroke-width="2.2"/>
    <circle cx="39" cy="41" r="5" fill="#f3ecdf"/>
  </g>
  <g transform="translate(656,140)">
    <circle cx="36" cy="36" r="34" fill="none" stroke="#d8432a" stroke-width="2"/>
    <circle cx="36" cy="36" r="28" fill="none" stroke="#d8432a" stroke-width="1"/>
    <text x="36" y="41" text-anchor="middle" fill="#d8432a" font-family="Palatino, Georgia, serif" font-size="13" font-weight="700">SVG</text>
  </g>

  <rect x="230" y="230" width="500" height="36" rx="8" fill="#1c1915"/>
  <text x="480" y="253" text-anchor="middle" fill="#f3ecdf" font-family="ui-monospace, SFMono-Regular, Menlo, Consolas, monospace" font-size="15"><ui-icon name="home" size="24px" color="stroke"></text>
</svg>

<br/>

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
