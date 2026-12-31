//! The scale of the meters: where each level is, its figures and the ruler
//! between them (U22), which the faders have too (U47). It is that of the family: the levels that matter, those
//! near full scale, have more room than the quiet ones.

/// The bottom of the meters, in decibels.
pub(super) const FLOOR: f32 = -60.0;
/// Ticks closer than this are not told apart.
const APART: f32 = 4.0;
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

/// How far apart the ticks of a meter may be, in decibels.
pub(super) const DECIBELS: [f32; 3] = [1.0, 2.5, 5.0];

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

/// Where the short ticks between figures that go up are, in points. Between two
/// figures they are the same decibels apart: one, or more where there is less
/// room, and never finer than those over them. `at`: where a value is.
/// `silence`: the figure that is no number of decibels. What is over it is
/// parted evenly, as far apart as the ticks that follow.
pub(super) fn ticks(
    at: impl Fn(f32) -> f32,
    figures: &[f32],
    steps: &[f32],
    silence: Option<f32>,
) -> Vec<f32> {
    let pairs = figures.iter().copied().zip(figures.iter().copied().skip(1));
    let (mut found, mut apart, mut finest) = (Vec::new(), APART, 0.0);
    for (low, high) in pairs.rev() {
        if silence == Some(low) {
            let (from, to) = (at(low), at(high));
            let count = ((to - from) / apart).round().max(1.0);
            let part = (to - from) / count;
            found.extend((1..count as usize).map(|n| from + part * n as f32));
            continue;
        }
        let ruled = |step: &f32| {
            let count = ((high - low) / step).round();
            // Only what parts it evenly: a figure is always on its tick.
            let even = (count * step - (high - low)).abs() < 0.01;
            let levels = (0..=count as usize).map(|n| at(low + step * n as f32));
            let places: Vec<f32> = levels.collect();
            (even && are_apart(&places, APART)).then_some((*step, places))
        };
        let mut allowed = steps.iter().filter(|step| **step >= finest);
        let Some((step, places)) = allowed.find_map(ruled) else {
            apart = at(high) - at(low);
            continue;
        };
        finest = step;
        apart = at(low + step) - at(low);
        let inner = places.len().saturating_sub(2);
        found.extend(places.into_iter().skip(1).take(inner));
    }
    found
}

fn are_apart(places: &[f32], least: f32) -> bool {
    let mut pairs = places.iter().zip(places.iter().skip(1));
    pairs.all(|(a, b)| b - a >= least)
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
            let places: Vec<f32> = some.iter().map(|db| share(*db) * long).collect();
            assert!(are_apart(&places, 20.0), "{long}");
        }
    }

    /// The gaps of a ruler, from the bottom up.
    fn gaps(at: &dyn Fn(f32) -> f32, figures: &[f32], steps: &[f32]) -> Vec<f32> {
        let mut all = ticks(at, figures, steps, Some(FLOOR));
        all.extend(figures.iter().map(|db| at(*db)));
        all.sort_by(f32::total_cmp);
        let next = all.iter().skip(1);
        all.iter().zip(next).map(|(a, b)| b - a).collect()
    }

    #[test]
    fn u22_the_ruler_is_as_fine_as_can_be_told_apart() {
        let at = |long: f32| move |db| share(db) * long;
        for long in [150.0, 230.0, 360.0, 700.0] {
            let gaps = gaps(&at(long), &figures(long, 20.0), &DECIBELS);
            assert!(
                gaps.iter().all(|gap| *gap >= APART * 0.75),
                "{long}: {gaps:?}"
            );
        }
        // One for each decibel where there is room.
        let fine = ticks(at(700.0), &figures(700.0, 20.0), &DECIBELS, Some(FLOOR));
        assert!(fine.contains(&at(700.0)(-1.0)));
    }

    #[test]
    fn u22_the_ruler_has_each_decibel_or_fewer_where_there_is_less_room() {
        let at = |db: f32| fl_model::Desk::OUTPUT.at(db) * 210.0;
        let figures = [FLOOR, -30.0, -20.0, -12.0, -6.0, 0.0, 6.0, 12.0];
        let ticks = ticks(at, &figures, &super::super::fader::STEPS, Some(FLOOR));
        let has = |db: f32| ticks.iter().any(|tick| (tick - at(db)).abs() < 0.01);
        assert!((1..6).all(|db| has(db as f32) && has(6.0 + db as f32)));
        assert!(has(-14.0) && has(-16.0) && has(-18.0) && !has(-13.0));
        assert!(has(-25.0) && !has(-21.0));
        // Down to silence they are evenly apart.
        let mut low: Vec<f32> = ticks.into_iter().filter(|at_| *at_ < at(-30.0)).collect();
        low.extend([0.0, at(-30.0)]);
        low.sort_by(f32::total_cmp);
        let gaps: Vec<f32> = low
            .iter()
            .zip(low.iter().skip(1))
            .map(|(a, b)| b - a)
            .collect();
        let first = gaps.first().copied().unwrap_or_default();
        assert!(
            gaps.len() > 1 && gaps.iter().all(|gap| (gap - first).abs() < 0.01),
            "{gaps:?}"
        );
    }
}
