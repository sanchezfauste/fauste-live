//! Where a video must be. The engine says it some times in a second, and
//! between two of them the projection counts by itself.

use std::time::Instant;

use fl_engine::director::Playing;

/// Farther than this it was moved, and it is not a matter of clocks.
const JUMP: f64 = 0.15;

#[derive(Debug, Clone, Copy)]
pub struct Follow {
    at: f64,
    since: Instant,
    paused: bool,
    looped: Option<(f64, f64)>,
}

impl Follow {
    pub fn new(playing: Playing, now: Instant) -> Self {
        Self {
            at: playing.secs,
            since: now,
            paused: playing.paused,
            looped: valid(playing.looped),
        }
    }

    pub fn looped(&self) -> Option<(f64, f64)> {
        self.looped
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// The moment of the file that must be seen.
    pub fn at(&self, now: Instant) -> f64 {
        if self.paused {
            return self.at;
        }
        let gone = now.saturating_duration_since(self.since).as_secs_f64();
        wrapped(self.at + gone, self.looped)
    }

    /// What the engine says now.
    pub fn tell(&mut self, playing: Playing, now: Instant) {
        let own = self.at(now);
        self.looped = valid(playing.looped);
        let mut away = playing.secs - own;
        if let Some((from, to)) = self.looped {
            // One of them has gone back already, and the other is about to.
            let long = to - from;
            let around = [away - long, away, away + long];
            let near = around
                .into_iter()
                .min_by(|a, b| a.abs().total_cmp(&b.abs()));
            away = near.unwrap_or(away);
        }
        let was_paused = std::mem::replace(&mut self.paused, playing.paused);
        self.since = now;
        self.at = if away.abs() > JUMP || playing.paused || was_paused {
            playing.secs
        } else {
            // Little by little, so that no image is seen twice.
            wrapped(own + away * 0.1, self.looped)
        };
    }
}

fn valid(looped: Option<(f64, f64)>) -> Option<(f64, f64)> {
    looped.filter(|(from, to)| to - from > 0.01)
}

fn wrapped(at: f64, looped: Option<(f64, f64)>) -> f64 {
    match looped {
        Some((from, to)) if at >= to => from + (at - to) % (to - from),
        _ => at,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn playing(secs: f64) -> Playing {
        Playing {
            secs,
            paused: false,
            looped: None,
        }
    }

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[track_caller]
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.002, "{a} is not {b}");
    }

    #[test]
    fn it_counts_by_itself_and_comes_near_little_by_little() {
        let now = Instant::now();
        let mut follow = Follow::new(playing(2.0), now);
        near(follow.at(now + ms(500)), 2.5);
        follow.tell(playing(2.55), now + ms(500));
        near(follow.at(now + ms(500)), 2.505);
        let mut at = now + ms(500);
        for _ in 0..60 {
            at += ms(33);
            let secs = 2.55 + (at - now - ms(500)).as_secs_f64();
            follow.tell(playing(secs), at);
        }
        let expected = 2.55 + (at - now - ms(500)).as_secs_f64();
        near(follow.at(at), expected);
    }

    #[test]
    fn one_that_is_moved_or_paused_is_there_at_once() {
        let now = Instant::now();
        let mut follow = Follow::new(playing(2.0), now);
        follow.tell(playing(9.0), now + ms(10));
        near(follow.at(now + ms(10)), 9.0);
        let paused = Playing {
            paused: true,
            ..playing(9.02)
        };
        follow.tell(paused, now + ms(20));
        near(follow.at(now + ms(5000)), 9.02);
        follow.tell(playing(9.02), now + ms(5000));
        near(follow.at(now + ms(5100)), 9.12);
    }

    #[test]
    fn a_loop_goes_back_by_itself_at_its_end() {
        let now = Instant::now();
        let looped = |secs| Playing {
            looped: Some((1.0, 3.0)),
            ..playing(secs)
        };
        let mut follow = Follow::new(looped(2.9), now);
        near(follow.at(now + ms(200)), 1.1);
        near(follow.at(now + ms(4200)), 1.1);
        // The engine has not gone back yet, or has already.
        follow.tell(looped(2.98), now + ms(110));
        near(follow.at(now + ms(110)), 1.007);
        follow.tell(looped(1.05), now + ms(120));
        near(follow.at(now + ms(120)), 1.02);
        // It leaves the loop.
        let mut follow = Follow::new(looped(2.9), now);
        follow.tell(playing(2.95), now + ms(50));
        near(follow.at(now + ms(250)), 3.15);
        let odd = Follow::new(
            Playing {
                looped: Some((3.0, 3.0)),
                ..playing(5.0)
            },
            now,
        );
        near(odd.at(now + ms(100)), 5.1);
    }
}
