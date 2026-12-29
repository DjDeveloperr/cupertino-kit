//! `cupertino-kit`: shared macOS Liquid Glass UI kit for Rune + libglass desktop apps on Linux.
//!
//! Provides a cohesive Apple-native design system — OKLCH WCAG-AA accent derivation, OLED dark
//! and crisp light themes, Liquid Glass chrome + automatic Hyprland `libglass` SHM region
//! publishing, inset-grouped cards, category tiles, vector 2FA countdown rings, search & secret
//! fields, switches, popovers, modal sheets, and SF-inspired icons.

pub mod account;
pub mod controls;
pub mod glass;
pub mod icons;
pub mod media;
pub mod navigation;
pub mod overlays;
pub mod power;
pub mod shell;
pub mod theme;

pub use account::*;
pub use controls::*;
pub use glass::{
    LibGlassBridge, Tint, docked_pane, glass, glass_btn, glass_over_compositor, glass_surface,
    material_surface,
};
pub use media::*;
pub use navigation::*;
pub use overlays::*;
pub use power::*;
pub use shell::*;
pub use theme::{Accent, Appearance, Glass, Theme};
