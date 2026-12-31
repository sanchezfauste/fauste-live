//! The scale of the meters: where each level is, its figures and the ruler
//! between them (U22), which the faders have too (U47). It is that of the family: the levels that matter, those
//! near full scale, have more room than the quiet ones.

/// The bottom of the meters, in decibels.
pub(super) const FLOOR: f32 = -60.0;
/// Ticks closer than this are not told apart.
const APART: f32 = 3.0;
/// Those that have a figure, the first ones before when not all of them fit.
const FIGURES: [f32; 11] = [
    0.0, FLOOR, -10.0, -20.0, -30.0, -40.0, -50.0, -5.0, -15.0, -25.0, -35.0,
];
/// What a figure says. An empty meter may be any silence, so its bottom is that
/// of the faders.
pub(super) fn figure(db: f32) -> String {
    match db {
        db if db <= FLOOR => "-∞".to_owned(),
        db => format!("{db:.0}"),
    }
}

/// How far apart the ticks between two figures may be, in decibels.
pub(super) const DECIBELS: [f32; 5] = [1.0, 2.0, 2.5, 5.0, 10.0];

/// How high a level is, in percent of full scale: each 10 dB under -20 have
/// less room than those over them.
fn deflection(db: f32) -> f32 {
    match db {
        db if db >= -20.0 => 50.0 + (db + 20.0) * 2.5,
        db if db >= -30.0 => 30.0 + (db + 30.0) * 2.0,
        db if db >= -40.0 => 15.0 + (db + 40.0) * 1.5,
        db if db >= -50.0 => 7.5 + (db + 50.0) * 0.75,
        db => 2.5 + (db + 60.0) * 0.5,
    }
}

/// Where a level is, from 0 (the bottom) to 1 (full scale).
pub(super) fn share(db: f32) -> f32 {
    let bottom = deflection(FLOOR);
    let db = db.clamp(FLOOR, 0.0);
    ((deflection(db) - bottom) / (100.0 - bottom)).clamp(0.0, 1.0)
}

/// The figures that fit in a scale this long, from the bottom up, when each
/// one takes so much of it.
pub(super) fn figures(long: f32, each: f32) -> Vec<f32> {
    let mut chosen: Vec<f32> = Vec::new();
    for mark in FIGURES {
        let far = |other: &f32| (share(*other) - share(mark)).abs() * long >= each;
        if chosen.iter().all(far) {
            chosen.push(mark);
        }
    }
    chosen.sort_by(f32::total_cmp);
    chosen
}

/// The short ticks between figures that go up: as many as can be told apart.
/// `at`: where a value is, in points.
pub(super) fn ticks(at: impl Fn(f32) -> f32, figures: &[f32], steps: &[f32]) -> Vec<f32> {
    let between = |(low, high): (f32, f32)| {
        let ruled = |step: &f32| {
            let count = ((high - low) / step).round();
            // Only what parts it evenly: a figure is always on its tick.
            let even = (count * step - (high - low)).abs() < 0.01;
            let levels = (1..count as usize).map(|n| low + step * n as f32);
            let levels: Vec<f32> = levels.collect();
            let ends = [&[low], &levels[..], &[high]].concat();
            (even && are_apart(&at, &ends, APART)).then_some(levels)
        };
        steps.iter().find_map(ruled).unwrap_or_default()
    };
    let pairs = figures.iter().copied().zip(figures.iter().copied().skip(1));
    pairs.flat_map(between).collect()
}

fn are_apart(at: impl Fn(f32) -> f32, values: &[f32], least: f32) -> bool {
    let next = values.iter().skip(1);
    let mut pairs = values.iter().zip(next);
    pairs.all(|(a, b)| at(*b) - at(*a) >= least)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u22_the_loud_levels_have_more_room() {
        assert_eq!((share(-90.0), share(FLOOR)), (0.0, 0.0));
        assert_eq!((share(0.0), share(6.0)), (1.0, 1.0));
        let rises = (-60..0).all(|db| share(db as f32) < share(db as f32 + 1.0));
        assert!(rises);
        assert!(share(0.0) - share(-20.0) > 0.5);
        // No jump where the slope changes.
        for db in [-50.0, -40.0, -30.0, -20.0] {
            assert!(share(db) - share(db - 0.01) < 0.001, "{db}");
        }
    }

    #[test]
    fn u22_a_longer_scale_has_more_figures() {
        assert_eq!(figures(1000.0, 20.0).len(), FIGURES.len());
        assert_eq!(figures(150.0, 20.0), [FLOOR, -30.0, -20.0, -10.0, 0.0]);
        for long in [60.0, 90.0, 150.0, 240.0, 360.0] {
            let some = figures(long, 20.0);
            assert_eq!((some.first(), some.last()), (Some(&FLOOR), Some(&0.0)));
            assert!(are_apart(|db| share(db) * long, &some, 20.0), "{long}");
        }
    }

    #[test]
    fn u22_the_ruler_has_what_can_be_told_apart() {
        for long in [60.0, 90.0, 150.0, 240.0, 360.0, 600.0] {
            let at = |db| share(db) * long;
            let figures = figures(long, 20.0);
            let ticks = ticks(at, &figures, &DECIBELS);
            assert!(!ticks.is_empty(), "{long}");
            assert!(ticks.iter().all(|tick| !figures.contains(tick)));
            let mut all = [figures, ticks].concat();
            all.sort_by(f32::total_cmp);
            assert!(are_apart(at, &all, APART), "{long}: {all:?}");
        }
        // Down to the bottom, also with the length of an output.
        let low = |tick: &f32| *tick < -50.0;
        let at = |db| share(db) * 230.0;
        assert!(ticks(at, &figures(230.0, 20.0), &DECIBELS).iter().any(low));
        // One for each decibel at the loud end, where there is room.
        let ticks = ticks(|db| share(db) * 360.0, &figures(360.0, 20.0), &DECIBELS);
        assert!(ticks.contains(&-1.0));
    }
}
