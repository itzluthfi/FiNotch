//! A countdown: runs, pauses, ends. Times are in ms on Windows' uptime
//! clock, which also runs while the PC sleeps.

use std::time::Duration;

use windows::Win32::System::SystemInformation::GetTickCount64;

use crate::events::{AppEvent, EventSender};

const MINUTE_MS: u64 = 60_000;
/// The waiting thread looks at the clock at least this often, so a timer
/// that ran out while the PC slept is noticed soon after it wakes.
const LOOK_MS: u64 = 20_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TimerMode {
    #[default]
    Countdown,
    Pomodoro,
    Stopwatch,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PomoPhase {
    #[default]
    Focus,
    ShortBreak,
    LongBreak,
}

impl PomoPhase {
    pub fn minutes(self) -> u32 {
        match self {
            PomoPhase::Focus => 25,
            PomoPhase::ShortBreak => 5,
            PomoPhase::LongBreak => 15,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PomoPhase::Focus => "Focus",
            PomoPhase::ShortBreak => "Break",
            PomoPhase::LongBreak => "Long break",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    Running { end: u64 },
    Paused { left: u64 },
    /// Stopwatch counting up from `start` (accumulated `base` ms before it).
    Counting { start: u64, base: u64 },
    /// Stopwatch paused at `elapsed` ms.
    Held { elapsed: u64 },
    /// Ran out, not yet dismissed.
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Timer {
    pub mode: TimerMode,
    pub state: State,
    pub minutes: u32,
    pub phase: PomoPhase,
    /// Completed focus rounds in the current Pomodoro cycle.
    pub rounds: u32,
    /// Counts starts, so an end set before a pause or a stop is ignored.
    pub run: u64,
}

impl Timer {
    pub fn set_mode(self, mode: TimerMode) -> Timer {
        if self.mode == mode {
            return self;
        }
        Timer { mode, state: State::Idle, phase: PomoPhase::Focus, rounds: 0, run: self.run + 1, ..self }
    }

    pub fn start(self, minutes: u32, now: u64) -> Timer {
        Timer {
            mode: TimerMode::Countdown,
            state: State::Running { end: now + u64::from(minutes) * MINUTE_MS },
            minutes,
            run: self.run + 1,
            ..self
        }
    }

    pub fn start_pomodoro(self, phase: PomoPhase, now: u64) -> Timer {
        let minutes = phase.minutes();
        Timer {
            mode: TimerMode::Pomodoro,
            phase,
            state: State::Running { end: now + u64::from(minutes) * MINUTE_MS },
            minutes,
            run: self.run + 1,
            ..self
        }
    }

    pub fn start_stopwatch(self, now: u64) -> Timer {
        Timer { mode: TimerMode::Stopwatch, state: State::Counting { start: now, base: 0 }, run: self.run + 1, ..self }
    }

    pub fn pause_or_go_on(self, now: u64) -> Timer {
        match self.state {
            State::Running { end } => Timer { state: State::Paused { left: end.saturating_sub(now) }, ..self },
            State::Paused { left } => Timer { state: State::Running { end: now + left }, run: self.run + 1, ..self },
            State::Counting { start, base } => Timer { state: State::Held { elapsed: base + now.saturating_sub(start) }, ..self },
            State::Held { elapsed } => Timer { state: State::Counting { start: now, base: elapsed }, run: self.run + 1, ..self },
            _ => self,
        }
    }

    pub fn stop(self) -> Timer {
        Timer { state: State::Idle, run: self.run + 1, ..self }
    }

    /// Advances a finished Pomodoro phase to the next one (every 4th focus gets a long break).
    pub fn next_phase(self) -> (PomoPhase, u32) {
        match self.phase {
            PomoPhase::Focus => {
                let rounds = self.rounds + 1;
                let phase = if rounds % 4 == 0 { PomoPhase::LongBreak } else { PomoPhase::ShortBreak };
                (phase, rounds)
            }
            PomoPhase::ShortBreak | PomoPhase::LongBreak => (PomoPhase::Focus, self.rounds),
        }
    }

    /// The wait begun as `run` is over: the timer's end, unless it was
    /// paused, stopped or started again since.
    pub fn ended(self, run: u64) -> Option<Timer> {
        if run != self.run || !matches!(self.state, State::Running { .. }) {
            return None;
        }
        if self.mode == TimerMode::Pomodoro {
            let (next, rounds) = self.next_phase();
            Some(Timer { state: State::Done, phase: next, rounds, ..self })
        } else {
            Some(Timer { state: State::Done, ..self })
        }
    }

    /// Elapsed milliseconds while the stopwatch runs or is paused.
    pub fn elapsed(self, now: u64) -> Option<u64> {
        match self.state {
            State::Counting { start, base } => Some(base + now.saturating_sub(start)),
            State::Held { elapsed } => Some(elapsed),
            _ => None,
        }
    }

    /// What is left, while there is a countdown.
    pub fn left(self, now: u64) -> Option<u64> {
        match self.state {
            State::Running { end } => Some(end.saturating_sub(now)),
            State::Paused { left } => Some(left),
            _ => None,
        }
    }

    /// How much is left (countdown/pomodoro), or 1-minute sweep (stopwatch), 1 to 0.
    pub fn fraction(self, now: u64) -> f32 {
        match self.state {
            State::Counting { .. } | State::Held { .. } => {
                let ms = self.elapsed(now).unwrap_or(0);
                ((ms % MINUTE_MS) as f32 / MINUTE_MS as f32).clamp(0.0, 1.0)
            }
            _ => {
                let total = u64::from(self.minutes.max(1)) * MINUTE_MS;
                self.left(now).map_or(0.0, |l| l as f32 / total as f32).clamp(0.0, 1.0)
            }
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self.state, State::Running { .. } | State::Counting { .. })
    }
}

/// "24:59", "1:00:00"; a started second counts whole.
pub fn left_text(ms: u64) -> String {
    let s = ms.div_ceil(1000);
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

pub fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}

/// Sends `TimerEnded` when the running `t` runs out.
pub fn wait(t: Timer, tx: EventSender) {
    let State::Running { end } = t.state else { return };
    crate::net::spawn("timer", move || {
        loop {
            let left = end.saturating_sub(now_ms());
            if left == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(left.min(LOOK_MS)));
        }
        tx.send(AppEvent::TimerEnded(t.run));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pausing_keeps_what_is_left() {
        let t = Timer::default().start(5, 1_000);
        assert_eq!(t.left(61_000), Some(240_000));
        let p = t.pause_or_go_on(61_000);
        assert_eq!(p.left(900_000), Some(240_000));
        let on = p.pause_or_go_on(900_000);
        assert_eq!((on.left(900_000), on.left(1_020_000)), (Some(240_000), Some(120_000)));
        assert!((on.fraction(900_000) - 0.8).abs() < 0.001);
    }

    #[test]
    fn only_the_current_runs_end_counts() {
        let t = Timer::default().start(5, 0);
        assert_eq!(t.ended(t.run).map(|t| t.state), Some(State::Done));
        assert_eq!(t.pause_or_go_on(10).ended(t.run), None);
        let resumed = t.pause_or_go_on(10).pause_or_go_on(20);
        assert_eq!(resumed.ended(t.run), None);
        assert_eq!(t.stop().ended(t.run), None);
        assert_eq!(t.start(15, 50).ended(t.run), None);
    }

    #[test]
    fn the_countdown_reads_like_a_clock() {
        assert_eq!(left_text(25 * 60_000), "25:00");
        assert_eq!(left_text(59_001), "1:00");
        assert_eq!(left_text(9_000), "0:09");
        assert_eq!(left_text(60 * 60_000), "1:00:00");
        assert_eq!(left_text(0), "0:00");
    }

    #[test]
    fn pomodoro_cycles_focus_short_and_long_break() {
        let mut t = Timer::default().start_pomodoro(PomoPhase::Focus, 0);
        assert_eq!(t.minutes, 25);
        for round in 1..=3 {
            let done = t.ended(t.run).unwrap();
            assert_eq!((done.state, done.phase, done.rounds), (State::Done, PomoPhase::ShortBreak, round));
            let brk = done.start_pomodoro(done.phase, 100);
            assert_eq!(brk.minutes, 5);
            let brk_done = brk.ended(brk.run).unwrap();
            assert_eq!((brk_done.phase, brk_done.rounds), (PomoPhase::Focus, round));
            t = brk_done.start_pomodoro(PomoPhase::Focus, 200);
        }
        let fourth = t.ended(t.run).unwrap();
        assert_eq!((fourth.phase, fourth.rounds), (PomoPhase::LongBreak, 4));
        assert_eq!(fourth.start_pomodoro(fourth.phase, 300).minutes, 15);
    }

    #[test]
    fn stopwatch_counts_up_pauses_and_resumes() {
        let s = Timer::default().start_stopwatch(1_000);
        assert_eq!(s.elapsed(11_000), Some(10_000));
        let held = s.pause_or_go_on(11_000);
        assert_eq!(held.elapsed(999_000), Some(10_000));
        let resumed = held.pause_or_go_on(999_000);
        assert_eq!(resumed.elapsed(1_004_000), Some(15_000));
    }
}
