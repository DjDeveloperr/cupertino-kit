# cupertino-kit

Shared macOS Liquid Glass UI kit for native Rust desktop apps built with [Rune](https://github.com/anomalyco/rune) and [libglass](https://github.com/DjDeveloperr/libglass).

Designed so Apple-style Linux apps (such as **Passwords** and **Lyra**) share one cohesive design language:

- **Liquid Glass & Compositor Bridge** — `glass()`, `docked_pane()`, `glass_btn()`, and `LibGlassBridge` (automatic `/dev/shm/libglass-<euid>` region publishing for 240 Hz Hyprland optical refraction, with graceful Reduce Transparency / non-Hyprland fallback).
- **Theme & Typography** — OLED-black dark mode, crisp light mode, WCAG-AA OKLCH accent derivation, Apple-inspired type scale (`LARGE_TITLE` through `CAPTION` + tabular `MONO_CODE`), and Core Animation spring curves (`SNAP`, `GLIDE`, `POPOVER_IN`, `SHEET_IN`).
- **Apple-Native Controls** — Inset grouped cards (`inset_group` / `inset_row`), sidebar category tile grids (`category_tile`), smooth GPU vector radial countdown rings (`countdown_ring`), recessed macOS search & secret fields, sliding toggle switches, monogram avatars, floating glass toasts, modal sheets, and empty states.
- **SF-Style Vector Icons** — Crisp 24×24 monochrome SVG icon set covering security, keychain, navigation, Wi-Fi, passkeys, and chrome actions.

## Running the Gallery

```bash
cargo run --example gallery
```

## License

MIT — see [LICENSE](LICENSE).
