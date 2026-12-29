# cupertino-kit

Shared macOS Liquid Glass UI kit for native Rust desktop apps built with [Rune](https://github.com/anomalyco/rune) and [libglass](https://github.com/DjDeveloperr/libglass).

Designed so Apple-style Linux apps (such as **Passwords** and **Lyra**) share one cohesive design language:

- **Liquid Glass & Compositor Bridge** — `glass()`, `docked_pane()`, `glass_btn()`, and `LibGlassBridge` (automatic `/dev/shm/libglass-<euid>` region publishing for 240 Hz Hyprland optical refraction, with graceful Reduce Transparency / non-Hyprland fallback).
- **Theme & Typography** — OLED-black dark mode, crisp light mode, WCAG-AA OKLCH accent derivation, Apple-inspired type scale (`LARGE_TITLE` through `CAPTION` + tabular `MONO_CODE`), and Core Animation spring curves (`SNAP`, `GLIDE`, `POPOVER_IN`, `SHEET_IN`).
- **Apple-Native Controls** — Inset grouped cards (`inset_group` / `inset_row`), sidebar category tile grids (`category_tile`), smooth GPU vector radial countdown rings (`countdown_ring`), recessed macOS search & secret fields, sliding toggle switches, monogram avatars, floating glass toasts, modal sheets, and empty states.
- **SF-Style Vector Icons** — Crisp 24×24 monochrome SVG icon set covering security, keychain, navigation, Wi-Fi, passkeys, and chrome actions.

## Choosing a power profile

Import `CupertinoAppExt` and call `.cupertino_low_power()` on a Rune app for utilities, or `.cupertino_media_low_power()` for scrolling artwork. Both paths prefer the low-power adapter, enable vsync, skip effect prewarming, and let every idle worker retire. Use `.cupertino_with_profile(profile)` to choose at runtime.

| Profile | Resident / volatile image budget | Frame latency | Ambient / unfocused cap |
| --- | --- | --- | --- |
| Utility | 12 / 24 MiB | 1 | 30 / 10 fps |
| Media | 32 / 64 MiB | 2 | 24 / 8 fps |

Use `MotionPolicy::new(activity, cx.is_reduced_motion())` for decorative animation decisions. `throttled_wait` and `deadline_wait` return `None` when hidden or sleeping. Apply them to visual refreshes only. Keep security and playback deadlines independent.

## Building a window

- **Shell and navigation** — Pass `ShellMetrics::compute(w, h)` to `split_shell`. Use `None` for closed panes and `docked_widths` for the widths to publish with `LibGlassBridge::sync_panes`. Attach Rune callbacks to `nav_row` and `menu_row` with `.on_press(...)`.
- **Glass** — Call `clear_when_inactive` on visibility and transparency changes, including when drawing stops. Publish regions only for compositor material. Use `Theme::resolve` for local blur over app content. A solid theme always disables blur. The optional client in `vendor/libglass` contains the MIT-licensed SHM code from libglass revision `3e9f3fa` with independent slot allocation for same-process panes.
- **Overlays** — Mount `anchored_popover`, `menu_popover` and `confirm_sheet` at the root. The dismiss callback handles Escape and outside clicks.
- **Account** — Compose `account_header`, `service_card`, `device_row` and `storage_meter` using Rune elements. Bind `verification_code_field` to a single `TextEdit` for numeric entry, formatted paste and six-digit submission.
- **Thumbnails** — Decode static images at `thumbnail_bucket(physical_px)`. Use `ThumbnailCache::get` and `is_missing` before fetching. Cache successes with `insert` and failures with `mark_missing` and a retry duration. Call `trim_for_rest` on suspension to retain up to a quarter of the RGBA budget.

## Running the examples

The gallery demonstrates utility controls. The library demonstrates adaptive navigation, a right inspector and a floating playback bar with sample data and no audio backend.

```bash
cargo run --example gallery
cargo run --example library
```

## License

MIT — see [LICENSE](LICENSE).
