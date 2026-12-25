//! Points earned in zones that aren't finished: the snowball a player rolls until a zone pays out.

use crate::net::ZoneView;
use snowblower_sim::config::*;

/// The snowball steps up a size, and a note, at each of these.
const STEPS: [f32; 7] = [25.0, 50.0, 100.0, 200.0, 400.0, 800.0, 1600.0];
/// Losing a few points at a step doesn't lose the step, or a contested patch would flicker.
const SLACK: f32 = 0.8;

/// What each slot's ground will pay when its zones finish, by the sum the server uses. A zone finishes at
/// `ZONE_COMPLETE`, so until then each patch counts as its part of that much ground. The finisher's bonus
/// is left out: it goes to whoever gets there.
pub fn tally(cells: &[u8], zone: &[u8], states: &[ZoneView], gold: Option<usize>) -> [f32; SLOTS] {
    let mut size = vec![0u32; states.len()];
    let mut by = vec![[0u32; SLOTS]; states.len()];
    for (&v, &z) in cells.iter().zip(zone) {
        let Some(n) = (z as usize).checked_sub(1).filter(|&n| n < states.len()) else { continue };
        size[n] += 1;
        if v & 15 == 0 {
            by[n][(v >> 4) as usize % SLOTS] += 1;
        }
    }
    let mut pots = [0.0; SLOTS];
    for (n, state) in states.iter().enumerate() {
        if state.state == 2 {
            continue;
        }
        let cleared = by[n].iter().sum::<u32>() as f64;
        let ground = cleared.max(size[n] as f64 * ZONE_COMPLETE).max(1.0);
        let each = zone_value(size[n] as usize, gold == Some(n)) / ground;
        for (pot, &mine) in pots.iter_mut().zip(&by[n]).skip(1) {
            *pot += (each * mine as f64) as f32;
        }
    }
    pots
}

/// 0 for a dusting, up to 7.
pub fn step(points: f32) -> u8 {
    STEPS.iter().filter(|&&s| points >= s).count() as u8
}

/// The step to show for `points`, having shown `was`.
pub fn settle(points: f32, was: u8) -> u8 {
    let now = step(points);
    let keeps = (was as usize).checked_sub(1).is_some_and(|k| points >= STEPS[k.min(6)] * SLACK);
    if now < was && keeps { was } else { now }
}

/// Metres. The ball's volume, not its width, follows the points, so it looks as big as it's worth.
pub fn radius(points: f32) -> f32 {
    if points < 3.0 { 0.0 } else { (0.13 * points.cbrt()).min(1.6) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_counts_for_what_it_will_pay_not_for_the_whole_zone() {
        let zone = vec![1u8; 100];
        let mut cells = vec![5u8; 100];
        let open = [ZoneView { state: 1, ..ZoneView::default() }];
        assert_eq!(tally(&cells, &zone, &open, None), [0.0; SLOTS]);
        cells[..19].fill(2 << 4);
        // 19 of the 95 cells that finish it, so a fifth of its 100 points.
        assert!((tally(&cells, &zone, &open, None)[2] - 20.0).abs() < 1e-3);
        assert!((tally(&cells, &zone, &open, Some(0))[2] - 30.0).abs() < 1e-3);
        // A rival's snow on top takes it away. A finished zone has already paid.
        cells[..19].fill(3 << 4 | 4);
        assert_eq!(tally(&cells, &zone, &open, None)[2], 0.0);
        cells.fill(2 << 4);
        assert_eq!(tally(&cells, &zone, &[ZoneView { state: 2, ..open[0] }], None)[2], 0.0);
    }

    #[test]
    fn steps_hold_through_small_losses() {
        assert_eq!((step(24.9), step(25.0), step(5000.0)), (0, 1, 7));
        assert_eq!((settle(95.0, 3), settle(79.0, 3), settle(210.0, 3)), (3, 2, 4));
        assert_eq!(settle(0.0, 7), 0);
    }

    #[test]
    fn eight_times_the_points_is_twice_the_ball() {
        assert!((radius(800.0) / radius(100.0) - 2.0).abs() < 1e-4);
        assert_eq!(radius(2.0), 0.0);
    }
}
