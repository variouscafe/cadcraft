//! Touch on the canvas: takes the touch events out of egui's raw input, runs them through the
//! gesture recognizer and turns the gestures into view changes.
//!
//! egui-winit reports one finger twice, as `Event::Touch` and as synthesized pointer events
//! (`PointerMoved`, `PointerButton`, `PointerGone`), and egui derives its own multi-touch zoom
//! from the touches. A touch that starts on the canvas is therefore removed from the frame's
//! events entirely, together with every pointer event of that frame, so the engine's mouse
//! handling (window selection, drag-to-pan) never sees it and each touch is applied exactly once,
//! by the recognizer. Touches that start elsewhere (bars, buttons) pass through untouched.

use cadcraft_engine::View;
use cadcraft_geom::{Bounds2, Vec2 as World};
use cadcraft_ui_egui::CadApp;
use cadcraft_ui_egui::canvas::Xf;
use egui::{Context, Event, Pos2, RawInput, Rect, TouchPhase, Vec2};

use crate::gesture::{Gesture, Phase, Recognizer, TouchInput};
use crate::motion::{FrameStats, Glide, TWEEN_SECS, ZoomTween, limit_factor};

/// The view may be zoomed out to this many times the drawing, and in to a millionth of it.
const MAX_SPAN: f64 = 20.0;
const MIN_SPAN: f64 = 1e-6;

/// What the current drawing allows: the view height range and the box the view center stays in.
#[derive(Clone, Copy)]
struct Limits {
    min_height: f64,
    max_height: f64,
    center: Bounds2,
}

#[derive(Default)]
pub struct TouchLayer {
    rec: Recognizer,
    /// Fingers (ids) that started on the canvas and are ours until they lift.
    captured: Vec<u64>,
    glide: Option<Glide>,
    tween: Option<ZoomTween>,
    /// When the animation last advanced.
    anim_last: f64,
    /// Zoom range and pan area, computed when a gesture needs them.
    limits: Option<Limits>,
    /// The user moved the view since it was last fitted.
    moved: bool,
    stats: FrameStats,
    last_frame: Option<f64>,
    /// Taps and long presses (canvas points), for the selection of M4.
    pub taps: Vec<Pos2>,
    pub long_presses: Vec<Pos2>,
    /// Double taps (the zoom already runs): the taps that made them were selections to undo.
    pub double_taps: Vec<Pos2>,
    /// Regions over the canvas (banners, sheets, the measure card) whose touches belong to the
    /// UI, not the view.
    pub blocked: Vec<Rect>,
    /// Where the (first) finger on the canvas is now, while it is down.
    pub finger: Option<Pos2>,
    /// The touch in progress began while a glide or zoom was running: it only stopped that
    /// motion, so it must not become a tap, double tap or long press.
    swallow: bool,
}

/// The transform of the current view over `rect`.
pub fn xf(app: &CadApp, rect: Rect) -> Option<(View, Xf)> {
    let view = app.session.state().ok()?.view();
    let scale = f64::from(rect.height()) / view.height.max(1e-12);
    Some((view, Xf { rect, center: view.center, scale, twist: view.twist }))
}

fn phase(p: TouchPhase) -> Phase {
    match p {
        TouchPhase::Start => Phase::Start,
        TouchPhase::Move => Phase::Move,
        TouchPhase::End => Phase::End,
        TouchPhase::Cancel => Phase::Cancel,
    }
}

impl TouchLayer {
    /// Whether the user moved the view since the last call (it clears the flag).
    pub fn take_moved(&mut self) -> bool {
        std::mem::take(&mut self.moved)
    }

    /// Whether anything is still moving or touching (the next frame must be drawn).
    pub fn animating(&self) -> bool {
        self.glide.is_some() || self.tween.is_some()
    }

    /// Stop everything (the screen changed, or the drawing was closed).
    pub fn reset(&mut self) {
        self.rec = Recognizer::default();
        self.captured.clear();
        self.glide = None;
        self.tween = None;
        self.limits = None;
        self.finger = None;
        self.swallow = false;
    }

    /// Remove the canvas touches (and the pointer echo) from `events`; the touches come back as
    /// recognizer input stamped with `time`.
    pub fn intercept(&mut self, events: &mut Vec<Event>, canvas: Rect, time: f64) -> Vec<TouchInput> {
        let mut inputs = Vec::new();
        let mut ours = !self.captured.is_empty();
        events.retain(|e| {
            let Event::Touch { id, phase: p, pos, .. } = e else { return true };
            let id = id.0;
            let mine = match p {
                TouchPhase::Start => canvas.contains(*pos) && !self.blocked.iter().any(|b| b.contains(*pos)) && !self.captured.contains(&id),
                _ => self.captured.contains(&id),
            };
            if !mine {
                return true;
            }
            ours = true;
            match p {
                TouchPhase::Start => self.captured.push(id),
                TouchPhase::End | TouchPhase::Cancel => self.captured.retain(|c| *c != id),
                TouchPhase::Move => {}
            }
            inputs.push(TouchInput { id, phase: phase(*p), pos: *pos, time });
            false
        });
        if ours {
            events.retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::PointerGone));
        }
        inputs
    }

    /// Run in `raw_input_hook` before egui sees the frame's input.
    pub fn process(&mut self, app: &mut CadApp, ctx: &Context, raw: &mut RawInput, active: bool) {
        let now = raw.time.or(self.last_frame).unwrap_or(0.0);
        let rect = app.canvas.rect.filter(|_| active);
        let Some(rect) = rect else {
            if !self.captured.is_empty() || self.animating() {
                self.reset();
            }
            return;
        };
        let inputs = self.intercept(&mut raw.events, rect, now);
        let gestures = self.recognize(inputs, now);
        let mut moving = !gestures.is_empty() || self.animating();
        for g in gestures {
            self.apply(app, rect, g, now);
        }
        moving |= self.animate(app, rect, now);
        self.record_frame(now, moving);
        if self.animating() {
            ctx.request_repaint();
        }
        if let Some(t) = self.rec.next_deadline() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((t - now).max(0.0) + 0.01));
        }
        if !self.rec.touching() && !self.animating() {
            self.limits = None;
        }
    }

    /// Run `inputs` through the recognizer. A touch that lands on a running glide or zoom tween
    /// stops it and is then only a stop: its tap, double tap and long press are dropped.
    fn recognize(&mut self, inputs: Vec<TouchInput>, now: f64) -> Vec<Gesture> {
        let mut gestures = Vec::new();
        for input in inputs {
            match input.phase {
                Phase::Start => {
                    if self.animating() {
                        self.swallow = true;
                        log::info!("touch stopped a glide or zoom: it will not be a tap");
                    }
                    self.glide = None;
                    self.tween = None;
                    self.finger = Some(input.pos);
                }
                Phase::Move => self.finger = Some(input.pos),
                Phase::End | Phase::Cancel => self.finger = None,
            }
            gestures.extend(self.rec.update(input));
        }
        gestures.extend(self.rec.tick(now));
        if self.swallow {
            gestures.retain(|g| !matches!(g, Gesture::Tap(_) | Gesture::DoubleTap(_) | Gesture::LongPress(_)));
            if self.captured.is_empty() {
                self.swallow = false;
            }
        }
        gestures
    }

    fn record_frame(&mut self, now: f64, moving: bool) {
        if moving && let Some(last) = self.last_frame {
            self.stats.add((now - last).clamp(0.0, 1.0));
        } else if !moving && let Some((n, avg, worst)) = self.stats.take() {
            // Frame interval while the view moved: one line per gesture (`logcat -s namsan`).
            if n >= 5 {
                log::info!("view motion: {n} frames, avg {avg:.1} ms, worst {worst:.1} ms");
            }
        }
        self.last_frame = Some(now);
    }

    fn apply(&mut self, app: &mut CadApp, rect: Rect, g: Gesture, now: f64) {
        match g {
            Gesture::Pan(d) => self.pan(app, rect, d),
            Gesture::Zoom { factor, focus } => self.zoom(app, rect, f64::from(factor), focus),
            Gesture::Fling(v) => {
                self.glide = Some(Glide::new(v));
                self.anim_last = now;
            }
            Gesture::DoubleTap(at) => {
                self.double_taps.push(at);
                self.start_tween(2.0, at, now);
            }
            Gesture::TwoFingerTap(at) => self.start_tween(0.5, at, now),
            Gesture::Tap(at) => self.taps.push(at),
            Gesture::LongPress(at) => self.long_presses.push(at),
        }
    }

    fn start_tween(&mut self, factor: f32, at: Pos2, now: f64) {
        self.tween = Some(ZoomTween::new(factor, at, TWEEN_SECS));
        self.glide = None;
        self.anim_last = now;
    }

    /// Advance the glide and the tween to `now`; whether either moved the view.
    fn animate(&mut self, app: &mut CadApp, rect: Rect, now: f64) -> bool {
        let dt = (now - self.anim_last).clamp(0.0, 0.05) as f32;
        if dt <= 0.0 || !self.animating() {
            return false;
        }
        self.anim_last = now;
        if let Some(mut g) = self.glide.take()
            && let Some(d) = g.step(dt)
        {
            self.pan(app, rect, d);
            self.glide = Some(g);
        }
        if let Some(mut t) = self.tween.take() {
            let (factor, done) = t.step(dt);
            self.zoom(app, rect, f64::from(factor), t.focus);
            if !done {
                self.tween = Some(t);
            }
        }
        true
    }

    fn pan(&mut self, app: &mut CadApp, rect: Rect, d: Vec2) {
        let Some((view, xf)) = xf(app, rect) else { return };
        // The view center stays inside the drawing, so a hard fling cannot lose it.
        let area = self.limits(app, rect).center;
        let c = view.center - xf.screen_delta_to_world(d);
        let center = World::new(c.x.clamp(area.min.x, area.max.x.max(area.min.x)), c.y.clamp(area.min.y, area.max.y.max(area.min.y)));
        if let Ok(st) = app.session.state_mut() {
            st.set_view_quiet(View { center, ..view });
            self.moved = true;
        }
    }

    fn zoom(&mut self, app: &mut CadApp, rect: Rect, factor: f64, focus: Pos2) {
        let Some((view, xf)) = xf(app, rect) else { return };
        let l = self.limits(app, rect);
        let factor = limit_factor(view.height, factor, l.min_height, l.max_height);
        if (factor - 1.0).abs() > 1e-12 && app.session.zoom_about(factor, xf.to_world(focus)).is_ok() {
            self.moved = true;
        }
    }

    /// The limits of the drawing: its extents (the zoom limits when it is empty) give the view
    /// height range [`MIN_SPAN`]..[`MAX_SPAN`] times their size and the area for the view center.
    fn limits(&mut self, app: &CadApp, rect: Rect) -> Limits {
        if let Some(l) = self.limits {
            return l;
        }
        let ext = app.session.doc().ok().map(|d| d.extents(&app.session.space())).filter(|e| !e.is_empty());
        let ext = ext.or_else(|| app.session.zoom_limits().ok()).unwrap_or_default();
        let aspect = f64::from(rect.width() / rect.height().max(1.0)).max(1e-3);
        let size = if ext.is_empty() { 10.0 } else { ext.height().max(ext.width() / aspect).max(1e-6) };
        let l = Limits {
            min_height: size * MIN_SPAN,
            max_height: size * MAX_SPAN,
            center: if ext.is_empty() { Bounds2::new(World::new(-1e9, -1e9), World::new(1e9, 1e9)) } else { ext },
        };
        self.limits = Some(l);
        l
    }
}

#[cfg(test)]
mod tests {
    use egui::{Modifiers, PointerButton, TouchDeviceId, TouchId, pos2};

    use super::*;

    fn touch(id: u64, p: TouchPhase, x: f32, y: f32) -> Event {
        Event::Touch { device_id: TouchDeviceId(0), id: TouchId(id), phase: p, pos: pos2(x, y), force: None }
    }

    fn pointer(x: f32, y: f32) -> [Event; 2] {
        [
            Event::PointerMoved(pos2(x, y)),
            Event::PointerButton { pos: pos2(x, y), button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE },
        ]
    }

    const CANVAS: Rect = Rect::from_min_max(pos2(0.0, 100.0), pos2(400.0, 700.0));

    #[test]
    fn a_canvas_touch_and_its_pointer_echo_never_reach_egui() {
        let mut layer = TouchLayer::default();
        let mut events = vec![touch(1, TouchPhase::Start, 200.0, 300.0)];
        events.extend(pointer(200.0, 300.0));
        events.push(Event::PointerGone);
        let inputs = layer.intercept(&mut events, CANVAS, 1.0);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(inputs.len(), 1);
    }

    #[test]
    fn a_touch_on_a_bar_passes_through_with_its_pointer_events() {
        let mut layer = TouchLayer::default();
        let mut events = vec![touch(1, TouchPhase::Start, 200.0, 50.0)];
        events.extend(pointer(200.0, 50.0));
        let inputs = layer.intercept(&mut events, CANVAS, 1.0);
        assert!(inputs.is_empty());
        assert_eq!(events.len(), 3);
    }

    #[test]
    fn a_touch_on_a_blocked_region_over_the_canvas_passes_through() {
        let mut layer = TouchLayer { blocked: vec![Rect::from_min_max(pos2(0.0, 100.0), pos2(400.0, 150.0))], ..TouchLayer::default() };
        let mut events = vec![touch(1, TouchPhase::Start, 200.0, 120.0)];
        events.extend(pointer(200.0, 120.0));
        assert!(layer.intercept(&mut events, CANVAS, 1.0).is_empty());
        assert_eq!(events.len(), 3);
        // Below the banner the canvas still gets its touches.
        let mut below = vec![touch(2, TouchPhase::Start, 200.0, 300.0)];
        assert_eq!(layer.intercept(&mut below, CANVAS, 1.0).len(), 1);
    }

    #[test]
    fn a_captured_finger_stays_ours_when_it_leaves_the_canvas() {
        let mut layer = TouchLayer::default();
        layer.intercept(&mut vec![touch(1, TouchPhase::Start, 200.0, 300.0)], CANVAS, 1.0);
        let mut events = vec![touch(1, TouchPhase::Move, 200.0, 20.0)];
        events.extend(pointer(200.0, 20.0));
        let inputs = layer.intercept(&mut events, CANVAS, 1.1);
        assert_eq!(inputs.len(), 1);
        assert!(events.is_empty());
        layer.intercept(&mut vec![touch(1, TouchPhase::End, 200.0, 20.0)], CANVAS, 1.2);
        // Released: a later touch on a bar passes through again.
        let mut events = vec![touch(2, TouchPhase::Start, 200.0, 20.0)];
        assert!(layer.intercept(&mut events, CANVAS, 2.0).is_empty());
        assert_eq!(events.len(), 1);
    }

    fn input(id: u64, phase: Phase, x: f32, y: f32, time: f64) -> TouchInput {
        TouchInput { id, phase, pos: pos2(x, y), time }
    }

    #[test]
    fn a_touch_that_stops_a_glide_is_not_a_tap() {
        let mut layer = TouchLayer { glide: Some(Glide::new(egui::vec2(800.0, 0.0))), ..TouchLayer::default() };
        layer.captured.push(1);
        assert!(layer.recognize(vec![input(1, Phase::Start, 200.0, 300.0, 1.0)], 1.0).is_empty());
        assert!(layer.glide.is_none(), "the touch stops the glide");
        layer.captured.clear();
        let after = layer.recognize(vec![input(1, Phase::End, 200.0, 300.0, 1.05)], 1.05);
        assert!(!after.iter().any(|g| matches!(g, Gesture::Tap(_) | Gesture::DoubleTap(_))), "{after:?}");
        // The next touch is an ordinary one again.
        layer.captured.push(2);
        layer.recognize(vec![input(2, Phase::Start, 200.0, 300.0, 2.0)], 2.0);
        layer.captured.clear();
        let tap = layer.recognize(vec![input(2, Phase::End, 200.0, 300.0, 2.05)], 2.05);
        assert!(tap.iter().any(|g| matches!(g, Gesture::Tap(_))), "{tap:?}");
    }

    #[test]
    fn a_touch_on_a_still_view_taps_and_reports_the_finger() {
        let mut layer = TouchLayer::default();
        layer.captured.push(1);
        layer.recognize(vec![input(1, Phase::Start, 50.0, 60.0, 1.0)], 1.0);
        assert_eq!(layer.finger, Some(pos2(50.0, 60.0)));
        layer.captured.clear();
        let g = layer.recognize(vec![input(1, Phase::End, 50.0, 60.0, 1.05)], 1.05);
        assert!(g.iter().any(|g| matches!(g, Gesture::Tap(_))));
        assert_eq!(layer.finger, None);
    }

    #[test]
    fn unrelated_events_are_kept() {
        let mut layer = TouchLayer::default();
        let mut events = vec![touch(1, TouchPhase::Start, 10.0, 300.0), Event::Text("a".into())];
        layer.intercept(&mut events, CANVAS, 1.0);
        assert_eq!(events.len(), 1);
    }
}
