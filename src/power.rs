//! Low-power GPU & idle-frame helpers for `cupertino-kit` Rune apps.
//!
//! Desktop utility apps (Passwords, Activity Monitor, Settings) should consume near-zero GPU
//! power at rest and avoid waking discrete GPUs on hybrid systems. Calling
//! [`CupertinoAppExt::cupertino_low_power`] applies Rune's low-power adapter preference, tight
//! VRAM suballocation policy, bounded image texture budget, and full worker retirement at deep idle.

use std::time::{Duration, Instant};

use rune::{App, Cx, GpuBudget, GpuMemoryPolicy, wgpu};

/// Extension helpers for `cupertino-kit` Rune view contexts.
pub trait CupertinoCxExt {
    /// Follows the desktop's configured text-scaling factor (`org.gnome.desktop.interface`
    /// `text-scaling-factor` on Linux via XDG Settings portal / GSettings,
    /// `UISettings.TextScaleFactor` on Windows, Dynamic Type on iOS, or `RUNE_TEXT_SCALE` in
    /// headless captures) by applying it as Rune UI zoom (`Cx::zoom`), returning the applied
    /// zoom factor (`1.0` unzoomed).
    ///
    /// Call this near the top of `view()` and pass the returned factor to
    /// [`crate::LibGlassBridge::sync_sidebar_zoomed`] /
    /// [`crate::LibGlassBridge::sync_panes_zoomed`] /
    /// [`crate::LibGlassBridge::sync_full_window_zoomed`] so compositor glass regions remain
    /// aligned in window points.
    fn apply_system_scale(&mut self) -> f32;
}

impl<S> CupertinoCxExt for Cx<S> {
    fn apply_system_scale(&mut self) -> f32 {
        let scale = self.system_text_scale();
        let clean = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        self.zoom(clean);
        clean
    }
}

/// Default bounded GPU residency budget for UI textures (favicons, small avatars, icons).
/// Keeps `<= 64 px` icons packed on shared atlas pages while preventing unbounded VRAM growth.
pub const DEFAULT_IMAGE_GPU_BUDGET: GpuBudget = GpuBudget {
    resident: 12 * 1024 * 1024,
    volatile: 24 * 1024 * 1024,
};

/// Texture budget for scrolling artwork and video thumbnails.
pub const MEDIA_IMAGE_GPU_BUDGET: GpuBudget = GpuBudget {
    resident: 32 * 1024 * 1024,
    volatile: 64 * 1024 * 1024,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PowerProfile {
    #[default]
    Utility,
    Media,
}

impl PowerProfile {
    pub const fn image_gpu_budget(self) -> GpuBudget {
        match self {
            Self::Utility => DEFAULT_IMAGE_GPU_BUDGET,
            Self::Media => MEDIA_IMAGE_GPU_BUDGET,
        }
    }

    pub const fn frame_latency(self) -> u32 {
        match self {
            Self::Utility => 1,
            Self::Media => 2,
        }
    }

    pub const fn ambient_fps(self) -> f32 {
        match self {
            Self::Utility => 30.0,
            Self::Media => 24.0,
        }
    }

    pub const fn unfocused_fps(self) -> f32 {
        match self {
            Self::Utility => 10.0,
            Self::Media => 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowActivity {
    #[default]
    Focused,
    Unfocused,
    Hidden,
    Sleeping,
}

impl WindowActivity {
    pub const fn is_visible(self) -> bool {
        matches!(self, Self::Focused | Self::Unfocused)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialPolicy {
    Compositor,
    LocalBlur,
    Tinted,
    Opaque,
}

/// Per-window policy. Recompute on focus, visibility or accessibility changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MotionPolicy {
    pub activity: WindowActivity,
    pub reduced_motion: bool,
}

impl MotionPolicy {
    pub const fn new(activity: WindowActivity, reduced_motion: bool) -> Self {
        Self {
            activity,
            reduced_motion,
        }
    }

    pub const fn allows_ambient_loop(self) -> bool {
        self.allows_decorative_animation()
    }

    pub const fn allows_decorative_animation(self) -> bool {
        !self.reduced_motion && matches!(self.activity, WindowActivity::Focused)
    }

    /// Reduced motion and reduced transparency are independent preferences.
    pub const fn effective_material(
        self,
        compositor_alive: bool,
        reduced_transparency: bool,
        low_power: bool,
    ) -> MaterialPolicy {
        if reduced_transparency || !self.activity.is_visible() {
            MaterialPolicy::Opaque
        } else if low_power || matches!(self.activity, WindowActivity::Unfocused) {
            MaterialPolicy::Tinted
        } else if compositor_alive {
            MaterialPolicy::Compositor
        } else {
            MaterialPolicy::LocalBlur
        }
    }
}

/// Extension trait configuring a Rune app for low GPU power and memory usage.
pub trait CupertinoAppExt<S: 'static> {
    fn cupertino_low_power(self) -> Self;

    /// Media-heavy apps can retain more artwork and a second frame in flight.
    fn cupertino_media_low_power(self) -> Self
    where
        Self: Sized,
    {
        self.cupertino_low_power()
    }

    fn cupertino_with_profile(self, profile: PowerProfile) -> Self
    where
        Self: Sized,
    {
        match profile {
            PowerProfile::Utility => self.cupertino_low_power(),
            PowerProfile::Media => self.cupertino_media_low_power(),
        }
    }
}

impl<S: 'static> CupertinoAppExt<S> for App<S> {
    fn cupertino_low_power(self) -> Self {
        self.cupertino_with_profile(PowerProfile::Utility)
    }

    fn cupertino_media_low_power(self) -> Self {
        self.cupertino_with_profile(PowerProfile::Media)
    }

    fn cupertino_with_profile(self, profile: PowerProfile) -> Self {
        self.gpu_power_preference(wgpu::PowerPreference::LowPower)
            .gpu_memory_policy(GpuMemoryPolicy::MemoryUsage)
            .image_gpu_budget(Some(profile.image_gpu_budget()))
            .prewarm_effects(false)
            .vsync(true)
            .frame_latency(profile.frame_latency())
            .ambient_fps(profile.ambient_fps())
            .unfocused_fps(profile.unfocused_fps())
            .reveal_fps(30.0)
            .task_pool_keep_threads(0)
    }
}

/// Coalesce periodic UI work. None means disarm the timer until visibility resumes.
/// Use real deadlines directly for non-visual work such as security timeouts.
pub fn throttled_wait(activity: WindowActivity, requested: Duration) -> Option<Duration> {
    let floor = match activity {
        WindowActivity::Focused => Duration::from_millis(16),
        WindowActivity::Unfocused => Duration::from_millis(250),
        WindowActivity::Hidden | WindowActivity::Sleeping => return None,
    };
    Some(requested.max(floor))
}

/// Schedule a visual refresh for an absolute deadline, avoiding overdue timer spin.
pub fn deadline_wait(activity: WindowActivity, deadline: Instant) -> Option<Duration> {
    throttled_wait(activity, deadline.saturating_duration_since(Instant::now()))
}

/// Exact sleep duration until the next whole-second UNIX boundary (`+15 ms` margin so the clock
/// has cleanly ticked past the boundary). Eliminates 10 Hz / 60 Hz continuous GPU wakeups for
/// 1-second UI indicators such as 2FA countdown rings.
pub fn next_second_wait(now_unix_secs: f64) -> Duration {
    let frac = now_unix_secs.fract();
    let rem = if frac.is_finite() && (0.0..1.0).contains(&frac) {
        1.0 - frac
    } else {
        1.0
    };
    let secs = (rem + 0.015).clamp(0.05, 1.05);
    Duration::from_secs_f64(secs)
}

/// Exact single-shot wait duration until a transient toast expires (instead of polling every
/// 200 ms).
pub fn toast_wait(expires_at: Instant) -> Duration {
    expires_at
        .saturating_duration_since(Instant::now())
        .max(Duration::from_millis(16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_second_wait_stays_bounded() {
        let w0 = next_second_wait(1_700_000_000.0);
        assert!(w0 >= Duration::from_millis(950) && w0 <= Duration::from_millis(1050));
        let w9 = next_second_wait(1_700_000_000.92);
        assert!(w9 >= Duration::from_millis(50) && w9 <= Duration::from_millis(150));
    }

    #[test]
    fn profiles_have_bounded_residency_and_cadence() {
        let u = PowerProfile::default();
        assert_eq!(u, PowerProfile::Utility);
        assert_eq!(
            (u.frame_latency(), u.ambient_fps(), u.unfocused_fps()),
            (1, 30., 10.)
        );
        let m = PowerProfile::Media;
        assert_eq!(
            (m.frame_latency(), m.ambient_fps(), m.unfocused_fps()),
            (2, 24., 8.)
        );
        for (profile, mib) in [(u, 12), (m, 32)] {
            let b = profile.image_gpu_budget();
            assert_eq!(b.resident, mib * 1024 * 1024);
            assert_eq!(b.volatile, b.resident * 2);
        }
    }

    #[test]
    fn motion_and_material_follow_activity_and_preferences() {
        use MaterialPolicy::*;
        use WindowActivity::*;
        for activity in [Focused, Unfocused, Hidden, Sleeping] {
            for reduced in [true, false] {
                let p = MotionPolicy::new(activity, reduced);
                assert_eq!(p.allows_ambient_loop(), activity == Focused && !reduced);
                assert_eq!(p.allows_decorative_animation(), p.allows_ambient_loop());
                assert_eq!(p.effective_material(true, true, false), Opaque);
                assert_eq!(
                    p.effective_material(true, false, true),
                    if activity.is_visible() {
                        Tinted
                    } else {
                        Opaque
                    }
                );
                assert_eq!(
                    p.effective_material(true, false, false),
                    match activity {
                        Focused => Compositor,
                        Unfocused => Tinted,
                        _ => Opaque,
                    }
                );
            }
        }
        assert_eq!(
            MotionPolicy::default().effective_material(false, false, false),
            LocalBlur
        );
    }

    #[test]
    fn inactive_windows_disarm_visual_deadlines() {
        use WindowActivity::*;
        assert_eq!(
            deadline_wait(Focused, Instant::now()),
            Some(Duration::from_millis(16))
        );
        assert_eq!(
            throttled_wait(Unfocused, Duration::ZERO),
            Some(Duration::from_millis(250))
        );
        assert_eq!(
            throttled_wait(Unfocused, Duration::from_secs(5)),
            Some(Duration::from_secs(5))
        );
        for activity in [Hidden, Sleeping] {
            assert_eq!(deadline_wait(activity, Instant::now()), None);
        }
    }

    #[test]
    fn apply_system_scale_tracks_os_text_scaling_factor() {
        use rune::{Env, Runtime, el};

        let mut rt = Runtime::new(
            (),
            |_: &(), cx: &mut Cx<()>| {
                let _ = cx.apply_system_scale();
                el().w_full().h_full()
            },
            (1000.0, 600.0),
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        assert_eq!(rt.zoom(), 1.0);
        assert_eq!(rt.viewport(), (1000.0, 600.0));
        assert_eq!(rt.env().scale, 2.0);

        rt.set_system_text_scale(0.8);
        rt.frame(1.0 / 60.0);
        assert!((rt.zoom() - 0.8).abs() < 1e-5);
        assert!((rt.viewport().0 - 1250.0).abs() < 0.01);
        assert!((rt.viewport().1 - 750.0).abs() < 0.01);
        assert!((rt.env().scale - 1.6).abs() < 1e-5);
    }
}
