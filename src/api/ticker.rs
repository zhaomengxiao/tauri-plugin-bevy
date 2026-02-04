//! Frame ticker helper for controlling frame rate in custom event loops.

use std::time::Duration;

use crate::BevyPluginOptions;

/// Frame ticker helper for controlling frame rate in custom event loops.
pub struct BevyFrameTicker {
    target_frame_duration: Duration,
    last_frame: std::time::Instant,
}

impl BevyFrameTicker {
    /// Create a new frame ticker with the target FPS.
    pub fn new(target_fps: u32) -> Self {
        Self {
            target_frame_duration: Duration::from_secs_f64(1.0 / target_fps as f64),
            last_frame: std::time::Instant::now(),
        }
    }

    /// Tick the frame ticker, calling the update function if enough time has elapsed.
    ///
    /// Returns true if the update function was called.
    pub fn tick<F>(&mut self, update_fn: F) -> bool
    where
        F: FnOnce(),
    {
        let now = std::time::Instant::now();
        let elapsed = now - self.last_frame;

        if elapsed >= self.target_frame_duration {
            update_fn();
            self.last_frame = now;
            true
        } else {
            false
        }
    }

    /// Sleep if needed to maintain target frame rate.
    pub fn sleep_if_needed(&self) {
        let elapsed = self.last_frame.elapsed();
        if elapsed < self.target_frame_duration {
            std::thread::sleep(self.target_frame_duration - elapsed);
        }
    }

    /// Get the target frame duration.
    pub fn target_duration(&self) -> Duration {
        self.target_frame_duration
    }

    /// Reset the last frame time to now.
    pub fn reset(&mut self) {
        self.last_frame = std::time::Instant::now();
    }
}

impl From<&BevyPluginOptions> for BevyFrameTicker {
    fn from(options: &BevyPluginOptions) -> Self {
        Self::new(options.target_fps)
    }
}
