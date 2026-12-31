//! A small, non-interactive desktop indicator on the existing overlay.
use smooth_compose::Layer;
use smooth_core::{
    color::{rgb, Color},
    rect,
};
use std::time::{Duration, Instant};
use windows::core::Result;
use windows_numerics::Vector3;

struct Slide {
    start: Instant,
    from: f32,
    to: f32,
}
impl Slide {
    fn new(start: Instant, from: f32, to: usize) -> Self {
        Self { start, from, to: to as f32 }
    }

    // Position in desktop slots, horizontal stretch and opacity.
    fn frame(&self, now: Instant) -> (f32, f32, f32) {
        let t = now.duration_since(self.start).as_secs_f32();
        let u = 1.0 - (1.0 - t / 0.235).max(0.0).powi(3);
        let delta = self.to - self.from;
        let stretch = 1.0 + 4.0 * u * (1.0 - u) * (delta.abs() * 0.54).min(1.1);
        (self.from + u * delta, stretch, ((1.0 - t) / 0.14).clamp(0.0, 1.0))
    }
}

pub struct Silk {
    pub layer: Layer,
    slide: Slide,
    count: usize,
    animate: bool,
}
impl Silk {
    pub fn new(layer: Layer) -> Self {
        Self { layer, slide: Slide::new(Instant::now(), 0.0, 0), count: 0, animate: true }
    }
    pub fn show(&mut self, old: usize, to: usize, count: usize, animate: bool) {
        let now = Instant::now();
        let from = if self.count == count { self.slide.frame(now).0 } else { old.min(count - 1) as f32 };
        self.slide = Slide::new(now, if animate { from } else { to as f32 }, to);
        self.count = count;
        self.animate = animate;
    }

    pub fn tick(&self, now: Instant, scale: f32, screen: (f32, f32), bottom: f32) -> Result<Option<Instant>> {
        let elapsed = now.duration_since(self.slide.start);
        if elapsed >= Duration::from_secs(1) {
            return Ok(None);
        }
        let (x, stretch, alpha) = self.slide.frame(now);
        let step = 30.0_f32.min((screen.0 - 80.0).max(1.0) / self.count as f32);
        let w = 46.0 + step * (self.count - 1) as f32;
        let cx = 16.0 + w / 2.0;
        let px = 39.0 + x * step;
        self.layer.visual.SetOffset(Vector3 { X: ((screen.0 / 2.0 - cx) * scale).round(), Y: ((screen.1 - bottom - 78.0) * scale).round(), Z: 0.0 })?;
        self.layer.visual.SetOpacity(if self.animate { alpha } else { 1.0 })?;
        self.layer.paint(w + 32.0, 72.0, scale, |p| {
            for i in 1..=7 {
                let r = i as f32 * 2.0;
                p.fill(rect(16.0 - r, 21.0 - r, w + 2.0 * r, 38.0 + 2.0 * r), 19.0 + r, Color::BLACK.alpha(0.036));
            }
            let pill = rect(16.0, 16.0, w, 38.0);
            p.fill_gradient(pill, 19.0, &[(0.0, rgb(0x353337).alpha(0.93)), (1.0, rgb(0x201e23).alpha(0.95))], false);
            p.stroke(pill, 19.0, 1.0, Color::WHITE.alpha(0.17));
            for i in 0..self.count {
                p.circle(39.0 + i as f32 * step, 35.0, 2.5_f32.min(step * 0.2), Color::WHITE.alpha(0.4));
            }
            let half = 11.5_f32.min(step * 0.4) * stretch;
            for i in 1..=7 {
                let r = i as f32 * 1.8;
                p.fill(rect(px - half - r, 31.5 - r, 2.0 * (half + r), 7.0 + 2.0 * r), 3.5 + r, rgb(0xffad61).alpha(0.055));
            }
            p.fill_gradient(rect(px - half, 31.5, half * 2.0, 7.0), 3.5, &[(0.0, rgb(0xffb77a)), (1.0, rgb(0xfff1dc))], true);
        })?;
        // Sleep through the stationary part of the animation.
        let ms = elapsed.as_millis();
        Ok(Some(if !self.animate {
            self.slide.start + Duration::from_secs(1)
        } else if (235..860).contains(&ms) {
            self.slide.start + Duration::from_millis(860)
        } else {
            now + Duration::from_millis(8)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reverses_from_current_position_and_resets_timeout() {
        let start = Instant::now();
        let mut slide = Slide::new(start, 0.0, 1);
        let turn = start + Duration::from_millis(60);
        let x = slide.frame(turn).0;
        assert!(x > 0.0 && x < 1.0);
        assert!(slide.frame(turn).1 > 1.0);
        slide = Slide::new(turn, x, 0);
        assert_eq!(slide.frame(turn).0, x);
        assert_eq!(slide.frame(start + Duration::from_secs(1)).0, 0.0);
        assert!(slide.frame(start + Duration::from_secs(1)).2 > 0.0);
        assert_eq!(slide.frame(turn + Duration::from_secs(1)).2, 0.0);
    }
}
