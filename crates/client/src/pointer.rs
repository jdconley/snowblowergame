//! Steering with a mouse: which way the cursor lies from the middle of the screen, and nothing else. How far it
//! is doesn't matter, and neither does where the machine is drawn, so a still hand holds a straight line.

/// Distance from the middle within which the cursor points nowhere, and the heading stays as it was.
pub const DEAD: f32 = 36.0;
/// Travel that counts as moving the mouse at all, once a game has started.
const WAKE: f32 = 6.0;
/// Takes steering back from the keys: this far, within `SWEEP_TIME` seconds. A knocked mouse does less.
pub const SWEEP: f32 = 110.0;
pub const SWEEP_TIME: f64 = 0.25;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Held {
    /// Nothing has steered yet.
    #[default]
    Fresh,
    Mouse,
    /// Keys or a thumb.
    Other,
}

/// Distances are in the units of the viewport: CSS pixels on the web.
#[derive(Default)]
pub struct Pointer {
    held: Held,
    at: Option<(f32, f32)>,
    /// Where the mouse has been lately, and when, oldest first.
    trail: Vec<(f64, f32, f32)>,
    now: f64,
}

impl Pointer {
    pub fn steering(&self) -> bool {
        self.held == Held::Mouse
    }

    /// There's a mouse, but nothing has steered yet. Never so on iOS, which doesn't mention one.
    pub fn waiting(&self) -> bool {
        self.held == Held::Fresh && self.at.is_some()
    }

    /// A new game: wherever the cursor was left means nothing until it moves.
    pub fn reset(&mut self) {
        self.held = Held::Fresh;
        self.trail.clear();
        self.trail.extend(self.at.map(|(x, y)| (self.now, x, y)));
    }

    /// A new round in the same game. Whoever's on the keys stays on them.
    pub fn round(&mut self) {
        if self.steering() {
            self.reset();
        }
    }

    /// Something else is steering.
    pub fn yield_to_other(&mut self) {
        self.held = Held::Other;
        self.trail.clear();
    }

    /// The mouse is here now. Browsers also say so when it hasn't moved.
    pub fn moved(&mut self, x: f32, y: f32) {
        self.at = Some((x, y));
        if self.steering() {
            return;
        }
        // Until something has steered, the place it was left stays the mark to measure from.
        if self.held == Held::Other {
            let now = self.now;
            self.trail.retain(|p| now - p.0 <= SWEEP_TIME);
        }
        self.trail.push((self.now, x, y));
        let enough = if self.held == Held::Fresh { WAKE } else { SWEEP };
        if self.trail.iter().any(|p| (x - p.1).hypot(y - p.2) >= enough) {
            self.held = Held::Mouse;
            self.trail.clear();
        } else if self.held == Held::Fresh {
            self.trail.truncate(1);
        }
    }

    pub fn frame(&mut self, dt: f64) {
        self.now += dt;
    }

    /// The way the mouse points on a screen this big, y down, if it's steering and far enough out to say.
    pub fn direction(&self, view: (f32, f32)) -> Option<(f32, f32)> {
        let (x, y) = self.at.filter(|_| self.steering())?;
        let (dx, dy) = (x - view.0 / 2.0, y - view.1 / 2.0);
        (dx.hypot(dy) > DEAD).then_some((dx, dy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: (f32, f32) = (1280.0, 720.0);

    /// Moves in a straight line, a step a frame.
    fn slide(p: &mut Pointer, from: (f32, f32), to: (f32, f32), seconds: f64) {
        let n = (seconds * 60.0).round().max(1.0) as i32;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            p.moved(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            p.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn a_cursor_left_lying_about_steers_nothing() {
        let mut p = Pointer::default();
        for _ in 0..100 {
            p.moved(640.0, 600.0);
            p.frame(0.016);
        }
        assert!(!p.steering() && p.direction(VIEW).is_none());
        p.moved(648.0, 600.0);
        assert!(p.steering());
        assert_eq!(p.direction(VIEW), Some((8.0, 240.0)));
        p.round();
        p.moved(650.0, 600.0);
        assert!(!p.steering());
        p.moved(655.0, 600.0);
        assert!(p.steering());
    }

    #[test]
    fn the_first_move_may_be_slow() {
        let mut p = Pointer::default();
        slide(&mut p, (300.0, 300.0), (310.0, 300.0), 4.0);
        assert!(p.steering());
    }

    #[test]
    fn the_middle_points_nowhere() {
        let mut p = Pointer::default();
        slide(&mut p, (900.0, 360.0), (640.0 + DEAD - 2.0, 360.0), 0.5);
        assert!(p.steering() && p.direction(VIEW).is_none());
        p.moved(640.0 + DEAD + 2.0, 360.0);
        assert!(p.direction(VIEW).is_some());
    }

    #[test]
    fn keys_keep_steering_through_a_nudge_or_a_drift() {
        let mut p = Pointer::default();
        slide(&mut p, (300.0, 300.0), (500.0, 300.0), 0.3);
        assert!(p.steering());
        p.yield_to_other();
        assert!(!p.steering());
        slide(&mut p, (500.0, 300.0), (540.0, 320.0), 0.05);
        assert!(!p.steering(), "a nudge");
        slide(&mut p, (540.0, 320.0), (900.0, 320.0), 3.0);
        assert!(!p.steering(), "a drift");
        for _ in 0..20 {
            slide(&mut p, (900.0, 320.0), (940.0, 320.0), 0.05);
            slide(&mut p, (940.0, 320.0), (900.0, 320.0), 0.05);
        }
        assert!(!p.steering(), "a wobble");
        slide(&mut p, (900.0, 320.0), (700.0, 200.0), 0.15);
        assert!(p.steering(), "a sweep");
        p.yield_to_other();
        p.round();
        p.moved(710.0, 200.0);
        assert!(!p.steering(), "a nudge in the next round");
    }

    #[test]
    fn a_sweep_made_while_a_key_is_down_is_forgotten() {
        let mut p = Pointer::default();
        for k in 0..30 {
            p.yield_to_other();
            p.moved(k as f32 * 40.0, 300.0);
            p.frame(1.0 / 60.0);
        }
        p.yield_to_other();
        p.moved(1180.0, 300.0);
        assert!(!p.steering());
    }
}
