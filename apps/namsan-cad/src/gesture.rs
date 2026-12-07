//! The touch gesture recognizer: pure state machine, no egui context, no clock of its own.
//!
//! Feed it every touch sample of the canvas ([`TouchInput`]: finger id, phase, position in
//! points = dp, time in seconds) and it answers with [`Gesture`]s. [`Recognizer::tick`] must also
//! be called with the current time so a held finger becomes a long press.
//!
//! Rules in short:
//! - One finger that stays within [`Config::tap_slop`] and lifts within [`Config::tap_time`] is a
//!   `Tap`; a second tap close in time and place also yields `DoubleTap` (after its `Tap`).
//! - One finger that leaves the slop pans (`Pan` deltas); lifting it at speed gives a `Fling`.
//! - Two fingers pan with their midpoint and zoom with their distance ratio at the same time
//!   (`Pan` then `Zoom` about the new midpoint, so the drawing stays under the fingers). Two
//!   fingers that touch and lift together without moving are a `TwoFingerTap`.
//! - When the finger count changes the reference points are rebased, so nothing jumps.
//! - A finger beyond the second is ignored, and so are a repeated Start of a finger that is down,
//!   an End of one that is not, and a Start that repeats the End of the same instant (the same
//!   touch delivered twice).

use egui::{Pos2, Vec2};

/// Thresholds, in points (dp) and seconds.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub tap_slop: f32,
    pub tap_time: f64,
    pub double_gap: f64,
    pub double_dist: f32,
    pub long_press: f64,
    /// Slower releases than this (points per second) are not flings.
    pub fling_min_speed: f32,
    /// Only motion in this window before the release counts for the fling speed.
    pub fling_window: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self { tap_slop: 8.0, tap_time: 0.3, double_gap: 0.3, double_dist: 24.0, long_press: 0.5, fling_min_speed: 120.0, fling_window: 0.1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Start,
    Move,
    End,
    Cancel,
}

#[derive(Clone, Copy, Debug)]
pub struct TouchInput {
    pub id: u64,
    pub phase: Phase,
    pub pos: Pos2,
    pub time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    /// Move the drawing with the fingers by this many points.
    Pan(Vec2),
    /// Scale by `factor` (> 1 zooms in) keeping the drawing under `focus` fixed.
    Zoom {
        factor: f32,
        focus: Pos2,
    },
    Tap(Pos2),
    DoubleTap(Pos2),
    TwoFingerTap(Pos2),
    LongPress(Pos2),
    /// The release velocity, points per second.
    Fling(Vec2),
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    start: Pos2,
    pos: Pos2,
    start_time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Idle,
    /// One finger down, still inside the tap slop.
    Pending,
    Panning,
    Pinching,
    /// The touch already did its job (long press, two-finger tap); wait until all fingers lift.
    Consumed,
}

pub struct Recognizer {
    cfg: Config,
    fingers: Vec<Finger>,
    mode: Mode,
    /// Position and time of the last `Tap`, for the double tap.
    last_tap: Option<(Pos2, f64)>,
    /// Id, position and time of the last finger lift, to drop a repeated delivery.
    last_end: Option<(u64, Pos2, f64)>,
    samples: Vec<(f64, Pos2)>,
    /// Two fingers came down together and have not moved: a two-finger tap may follow.
    two_tap: bool,
    /// When the first of the two fingers came down.
    two_start: f64,
    prev_dist: f32,
    prev_mid: Pos2,
}

impl Default for Recognizer {
    fn default() -> Self {
        Self::new(Config::default())
    }
}

impl Recognizer {
    pub fn new(cfg: Config) -> Self {
        Self {
            cfg,
            fingers: Vec::new(),
            mode: Mode::Idle,
            last_tap: None,
            last_end: None,
            samples: Vec::new(),
            two_tap: false,
            two_start: 0.0,
            prev_dist: 0.0,
            prev_mid: Pos2::ZERO,
        }
    }

    /// Whether any finger is down.
    pub fn touching(&self) -> bool {
        !self.fingers.is_empty()
    }

    /// When [`Recognizer::tick`] next has something to say (the long-press time), if ever.
    pub fn next_deadline(&self) -> Option<f64> {
        match (self.mode, self.fingers.first()) {
            (Mode::Pending, Some(f)) if self.fingers.len() == 1 => Some(f.start_time + self.cfg.long_press),
            _ => None,
        }
    }

    pub fn tick(&mut self, now: f64) -> Vec<Gesture> {
        match self.next_deadline() {
            Some(t) if now >= t => {
                self.mode = Mode::Consumed;
                self.fingers.first().map(|f| Gesture::LongPress(f.pos)).into_iter().collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn update(&mut self, input: TouchInput) -> Vec<Gesture> {
        let mut out = Vec::new();
        match input.phase {
            Phase::Start => self.start(input),
            Phase::Move => self.moved(input, &mut out),
            Phase::End => self.end(input, &mut out),
            Phase::Cancel => self.reset(),
        }
        out
    }

    fn reset(&mut self) {
        self.fingers.clear();
        self.samples.clear();
        self.mode = Mode::Idle;
        self.two_tap = false;
    }

    fn start(&mut self, input: TouchInput) {
        if self.fingers.iter().any(|f| f.id == input.id) || self.fingers.len() >= 2 {
            return;
        }
        // The same touch delivered a second time right after it ended.
        if let Some((id, pos, t)) = self.last_end
            && id == input.id
            && input.time - t < 0.02
            && (input.pos - pos).length() < 1.0
        {
            return;
        }
        self.fingers.push(Finger { id: input.id, start: input.pos, pos: input.pos, start_time: input.time });
        match self.fingers.len() {
            1 => {
                self.mode = Mode::Pending;
                self.samples.clear();
                self.samples.push((input.time, input.pos));
            }
            _ => {
                // A second finger: pinch, unless the touch is already used up.
                if self.mode != Mode::Consumed {
                    self.two_tap = self.mode == Mode::Pending;
                    self.two_start = self.fingers[0].start_time;
                    self.mode = Mode::Pinching;
                    self.rebase_pinch();
                }
            }
        }
    }

    fn rebase_pinch(&mut self) {
        if let [a, b] = self.fingers[..] {
            self.prev_dist = (b.pos - a.pos).length();
            self.prev_mid = a.pos.lerp(b.pos, 0.5);
        }
    }

    fn moved(&mut self, input: TouchInput, out: &mut Vec<Gesture>) {
        let Some(i) = self.fingers.iter().position(|f| f.id == input.id) else { return };
        if self.fingers[i].pos == input.pos {
            return;
        }
        let last = self.fingers[i].pos;
        self.fingers[i].pos = input.pos;
        match self.mode {
            Mode::Pending => {
                let f = self.fingers[i];
                self.samples.push((input.time, input.pos));
                if (f.pos - f.start).length() > self.cfg.tap_slop {
                    self.mode = Mode::Panning;
                    out.push(Gesture::Pan(f.pos - f.start));
                }
            }
            Mode::Panning => {
                self.samples.push((input.time, input.pos));
                out.push(Gesture::Pan(input.pos - last));
            }
            Mode::Pinching => self.pinch_move(out),
            Mode::Idle | Mode::Consumed => {}
        }
    }

    fn pinch_move(&mut self, out: &mut Vec<Gesture>) {
        let [a, b] = self.fingers[..] else { return };
        if self.two_tap && ((a.pos - a.start).length() > self.cfg.tap_slop || (b.pos - b.start).length() > self.cfg.tap_slop) {
            self.two_tap = false;
        }
        let dist = (b.pos - a.pos).length();
        let mid = a.pos.lerp(b.pos, 0.5);
        if !self.two_tap {
            let pan = mid - self.prev_mid;
            if pan != Vec2::ZERO {
                out.push(Gesture::Pan(pan));
            }
            if self.prev_dist > 1.0 && dist > 1.0 && (dist / self.prev_dist - 1.0).abs() > 1e-4 {
                out.push(Gesture::Zoom { factor: dist / self.prev_dist, focus: mid });
            }
        }
        self.prev_dist = dist;
        self.prev_mid = mid;
    }

    fn end(&mut self, input: TouchInput, out: &mut Vec<Gesture>) {
        let Some(i) = self.fingers.iter().position(|f| f.id == input.id) else { return };
        let f = self.fingers.remove(i);
        self.last_end = Some((f.id, input.pos, input.time));
        match self.mode {
            Mode::Pending if self.fingers.is_empty() => self.tap(f, input, out),
            Mode::Panning if self.fingers.is_empty() => {
                self.samples.push((input.time, input.pos));
                out.extend(self.fling(input.time));
            }
            Mode::Pinching => {
                if self.two_tap && input.time - self.two_start <= self.cfg.tap_time {
                    let other = self.fingers.first().map_or(f.pos, |o| o.pos);
                    out.push(Gesture::TwoFingerTap(f.pos.lerp(other, 0.5)));
                    self.mode = Mode::Consumed;
                } else if self.fingers.is_empty() {
                    self.mode = Mode::Idle;
                } else {
                    // Back to one finger: it pans from where it is now.
                    self.mode = Mode::Panning;
                    self.samples.clear();
                }
                self.two_tap = false;
            }
            _ => {}
        }
        if self.fingers.is_empty() {
            self.mode = Mode::Idle;
            self.samples.clear();
        }
    }

    fn tap(&mut self, f: Finger, input: TouchInput, out: &mut Vec<Gesture>) {
        if input.time - f.start_time > self.cfg.tap_time {
            return;
        }
        out.push(Gesture::Tap(input.pos));
        match self.last_tap {
            Some((p, t)) if input.time - t <= self.cfg.double_gap && (input.pos - p).length() <= self.cfg.double_dist => {
                out.push(Gesture::DoubleTap(input.pos));
                self.last_tap = None;
            }
            _ => self.last_tap = Some((input.pos, input.time)),
        }
    }

    /// The release velocity from the samples of the last [`Config::fling_window`] seconds.
    fn fling(&self, now: f64) -> Option<Gesture> {
        let &(t_last, p_last) = self.samples.last()?;
        let &(t0, p0) = self.samples.iter().find(|(t, _)| now - t <= self.cfg.fling_window)?;
        let dt = (t_last - t0) as f32;
        if dt <= 1e-4 {
            return None;
        }
        let v = (p_last - p0) / dt;
        (v.length() >= self.cfg.fling_min_speed).then_some(Gesture::Fling(v))
    }
}

#[cfg(test)]
#[path = "gesture_tests.rs"]
mod tests;
