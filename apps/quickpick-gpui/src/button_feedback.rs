use std::time::{Duration, Instant};

pub const RELEASE_DURATION: Duration = Duration::from_millis(160);

/// Paint feedback only; activation remains owned by the accessible Kit button.
#[derive(Clone, Default)]
pub struct Feedback {
    pub hovered: bool,
    pub pressed: bool,
    released_at: Option<Instant>,
}
impl Feedback {
    pub fn hover(&mut self, hovered: bool, now: Instant) {
        self.hovered = hovered;
        if !hovered {
            self.release(now);
        }
    }
    pub fn press(&mut self) {
        self.pressed = true;
        self.released_at = None;
    }
    pub fn release(&mut self, now: Instant) {
        if self.pressed {
            self.pressed = false;
            self.released_at = Some(now);
        }
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn release_progress(&self, now: Instant) -> Option<f32> {
        let elapsed = now.saturating_duration_since(self.released_at?);
        (elapsed < RELEASE_DURATION).then(|| elapsed.as_secs_f32() / RELEASE_DURATION.as_secs_f32())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quick_click_keeps_release_feedback_without_holding_pressed_state() {
        let now = Instant::now();
        let mut f = Feedback::default();
        f.hover(true, now);
        f.press();
        f.release(now);
        assert!(f.hovered);
        assert!(!f.pressed);
        assert_eq!(f.release_progress(now), Some(0.));
    }
    #[test]
    fn leaving_while_pressed_releases_once_without_restarting_on_mouse_up() {
        let now = Instant::now();
        let mut f = Feedback::default();
        f.press();
        f.hover(false, now);
        f.release(now + Duration::from_millis(40));
        assert!(!f.pressed && !f.hovered);
        assert_eq!(
            f.release_progress(now + Duration::from_millis(80)),
            Some(0.5)
        );
    }
    #[test]
    fn a_new_press_cancels_the_previous_release() {
        let now = Instant::now();
        let mut f = Feedback::default();
        f.press();
        f.release(now);
        f.press();
        assert!(f.pressed);
        assert_eq!(f.release_progress(now), None);
    }
    #[test]
    fn disabling_or_deactivating_clears_every_transient_state() {
        let now = Instant::now();
        let mut f = Feedback::default();
        f.hover(true, now);
        f.press();
        f.release(now);
        f.reset();
        assert!(!f.pressed && !f.hovered);
        assert_eq!(f.release_progress(now), None);
    }
    #[test]
    fn release_feedback_has_a_bounded_lifetime() {
        let now = Instant::now();
        let mut f = Feedback::default();
        f.press();
        f.release(now);
        assert_eq!(f.release_progress(now - Duration::from_millis(1)), Some(0.));
        assert_eq!(f.release_progress(now + RELEASE_DURATION), None);
        assert_eq!(f.release_progress(now + Duration::from_secs(2)), None);
    }
}

#[derive(Clone, Copy, Default)]
pub struct Presentation {
    pub hover: f32,
    pub press: f32,
    pub focus: f32,
    pub running: bool,
}
impl Presentation {
    pub fn scale(&self) -> f32 {
        1. - 0.035 * self.press.clamp(0., 1.)
    }
}
#[derive(Clone)]
struct Track {
    from: f32,
    target: f32,
    started: Instant,
    duration: Duration,
}
impl Track {
    fn value(&self, now: Instant) -> f32 {
        if self.duration.is_zero() {
            return self.target;
        }
        let t = (now.saturating_duration_since(self.started).as_secs_f32()
            / self.duration.as_secs_f32())
        .clamp(0., 1.);
        self.from + (self.target - self.from) * (t * t * (3. - 2. * t))
    }
    fn sample(&mut self, target: f32, now: Instant, duration: Duration) -> (f32, bool) {
        if duration.is_zero() {
            self.from = target;
            self.target = target;
            self.duration = duration;
            return (target, false);
        }
        if self.target != target {
            self.from = self.value(now);
            self.target = target;
            self.started = now;
            self.duration = duration;
        }
        let value = self.value(now);
        (
            value,
            self.from != self.target && now.saturating_duration_since(self.started) < self.duration,
        )
    }
}
#[derive(Clone)]
pub struct Motion {
    tracks: [Track; 3],
}
impl Motion {
    pub fn new(now: Instant) -> Self {
        Self {
            tracks: std::array::from_fn(|_| Track {
                from: 0.,
                target: 0.,
                started: now,
                duration: Duration::ZERO,
            }),
        }
    }
    pub fn sample(
        &mut self,
        feedback: &Feedback,
        focused: bool,
        now: Instant,
        snap: bool,
    ) -> Presentation {
        let pulse = if snap {
            0.
        } else {
            feedback.release_progress(now).map(|p| 1. - p).unwrap_or(0.)
        };
        let targets = [
            f32::from(feedback.hovered),
            if feedback.pressed { 1. } else { pulse },
            f32::from(focused),
        ];
        let mut values = [0.; 3];
        let mut running = false;
        for i in 0..3 {
            let ms = if snap {
                0
            } else if i == 1 {
                if feedback.pressed { 70 } else { 140 }
            } else {
                100
            };
            let (value, active) = self.tracks[i].sample(targets[i], now, Duration::from_millis(ms));
            values[i] = value;
            running |= active;
        }
        Presentation {
            hover: values[0],
            press: values[1],
            focus: values[2],
            running: !snap && (running || feedback.release_progress(now).is_some()),
        }
    }
}
#[cfg(test)]
mod motion_tests {
    use super::*;
    #[test]
    fn rapid_hover_reversals_continue_from_the_current_value() {
        let start = Instant::now();
        let mut f = Feedback::default();
        let mut m = Motion::new(start);
        f.hover(true, start);
        m.sample(&f, false, start, false);
        let t = start + Duration::from_millis(35);
        let before = m.sample(&f, false, t, false).hover;
        f.hover(false, t);
        let after = m.sample(&f, false, t, false).hover;
        assert!((before - after).abs() < 0.000001);
        let t = t + Duration::from_millis(20);
        let before = m.sample(&f, false, t, false).hover;
        f.hover(true, t);
        let after = m.sample(&f, false, t, false).hover;
        assert!((before - after).abs() < 0.000001);
    }
    #[test]
    fn release_never_jumps_to_the_full_pressed_color() {
        let start = Instant::now();
        let mut f = Feedback::default();
        let mut m = Motion::new(start);
        f.press();
        m.sample(&f, false, start, false);
        let t = start + Duration::from_millis(15);
        let before = m.sample(&f, false, t, false).press;
        f.release(t);
        let after = m.sample(&f, false, t, false).press;
        assert!((before - after).abs() < 0.000001);
        assert!(after < 1.);
    }
    #[test]
    fn motion_stops_after_release_and_reduce_motion_snaps() {
        let start = Instant::now();
        let mut f = Feedback::default();
        let mut m = Motion::new(start);
        f.hover(true, start);
        f.press();
        let frame = m.sample(&f, true, start, true);
        assert!(!frame.running);
        assert_eq!(frame.press, 1.);
        assert!((frame.scale() - 0.965).abs() < 0.000001);
        f.release(start);
        let reduced_release = m.sample(&f, false, start, true);
        assert_eq!(reduced_release.press, 0.);
        assert!(!reduced_release.running);
        m.sample(&f, false, start, false);
        f.reset();
        m.sample(&f, false, start + Duration::from_millis(200), false);
        let frame = m.sample(&f, false, start + Duration::from_secs(1), false);
        assert!(!frame.running);
        assert_eq!(frame.scale(), 1.);
        assert_eq!(frame.hover, 0.);
    }
}
