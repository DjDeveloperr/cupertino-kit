//! Low-power GPU & idle-frame helpers for `cupertino-kit` Rune apps.
//!
//! Desktop utility apps (Passwords, Activity Monitor, Settings) should consume near-zero GPU
//! power at rest and avoid waking discrete GPUs on hybrid systems. Calling
//! [`CupertinoAppExt::cupertino_low_power`] applies Rune's low-power adapter preference, tight
//! VRAM suballocation policy, bounded image texture budget, and single idle worker thread.

use std::time::{Duration, Instant};

use rune::{App, GpuBudget, GpuMemoryPolicy, wgpu};

/// Default bounded GPU residency budget for UI textures (favicons, small avatars, icons).
/// Keeps `<= 64 px` icons packed on shared atlas pages while preventing unbounded VRAM growth.
pub const DEFAULT_IMAGE_GPU_BUDGET: GpuBudget = GpuBudget {
    resident: 12 * 1024 * 1024,
    volatile: 24 * 1024 * 1024,
};

/// Extension trait configuring a Rune [`App`] for minimal GPU power & memory usage.
pub trait CupertinoAppExt<S: 'static> {
    /// Applies low-power defaults suited to native desktop utilities:
    /// - `wgpu::PowerPreference::LowPower` (prefers integrated GPU when available; still honors
    ///   `WGPU_ADAPTER_NAME` / `WGPU_POWER_PREF` overrides)
    /// - `GpuMemoryPolicy::MemoryUsage` (smaller Vulkan/DX12 suballocation blocks)
    /// - Bounded 12 MiB resident / 24 MiB volatile image texture budget
    /// - Lazy effect shader compilation (`prewarm_effects(false)`)
    /// - Single warm background task-pool thread (`task_pool_keep_threads(1)`)
    fn cupertino_low_power(self) -> Self;
}

impl<S: 'static> CupertinoAppExt<S> for App<S> {
    fn cupertino_low_power(self) -> Self {
        self.gpu_power_preference(wgpu::PowerPreference::LowPower)
            .gpu_memory_policy(GpuMemoryPolicy::MemoryUsage)
            .image_gpu_budget(Some(DEFAULT_IMAGE_GPU_BUDGET))
            .prewarm_effects(false)
            .task_pool_keep_threads(1)
    }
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
}
