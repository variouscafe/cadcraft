//! Measuring two points: the state machine, the numbers and how they read in the drawing's
//! units. Platform independent.

use cadcraft_engine::doc::Drawing;
use cadcraft_engine::snap::{self, mode};
use cadcraft_engine::units::{format_angle, format_distance};
use cadcraft_geom::Vec2;

/// Object snaps measuring uses: endpoint, midpoint, center, intersection.
pub const SNAPS: u32 = mode::END | mode::MID | mode::CEN | mode::INT;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Measure {
    #[default]
    Off,
    /// Waiting for the first point.
    First,
    /// The first point is set.
    Second(Vec2),
    /// Both points set: the result shows.
    Done(Vec2, Vec2),
}

impl Measure {
    pub fn active(&self) -> bool {
        *self != Self::Off
    }

    /// A point was placed: the next state.
    pub fn place(self, p: Vec2) -> Self {
        match self {
            Self::Off => Self::Off,
            Self::First | Self::Done(..) => Self::Second(p),
            Self::Second(a) => Self::Done(a, p),
        }
    }
}

/// What the two points give, in world units (angle in degrees counterclockwise from +X).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Result2 {
    pub distance: f64,
    pub dx: f64,
    pub dy: f64,
    pub angle: f64,
}

pub fn between(a: Vec2, b: Vec2) -> Result2 {
    let d = b - a;
    Result2 { distance: d.len(), dx: d.x, dy: d.y, angle: d.y.atan2(d.x).to_degrees().rem_euclid(360.0) }
}

/// The drawing's unit settings (LUNITS, LUPREC, AUNITS, AUPREC, INSUNITS).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Units {
    pub lunits: i64,
    pub luprec: i64,
    pub aunits: i64,
    pub auprec: i64,
    pub insunits: i64,
}

impl Units {
    pub fn of(d: &Drawing) -> Self {
        let h = &d.header;
        Self { lunits: h.i64("LUNITS", 2), luprec: h.i64("LUPREC", 4), aunits: h.i64("AUNITS", 0), auprec: h.i64("AUPREC", 0), insunits: h.i64("INSUNITS", 0) }
    }

    /// A length as the drawing writes it, with the unit name when it is a plain number.
    pub fn length(&self, v: f64) -> String {
        let s = format_distance(v, self.lunits, self.luprec);
        let s = if self.lunits == 2 { trim_zeros(&s) } else { s };
        // Engineering and architectural lengths carry their own marks (' and ").
        match (self.lunits, unit_name(self.insunits)) {
            (1 | 2 | 5, Some(u)) => format!("{s} {u}"),
            _ => s,
        }
    }

    /// An area, in squared units.
    pub fn area(&self, v: f64) -> String {
        let s = trim_zeros(&format_distance(v, 2, self.luprec));
        match unit_name(self.insunits) {
            Some(u) => format!("{s} {u}²"),
            None => s,
        }
    }

    /// An angle given in degrees.
    pub fn angle(&self, deg: f64) -> String {
        let s = format_angle(deg.to_radians(), self.aunits, self.auprec);
        // Decimal degrees come without a mark; the others (d/'/", grads, radians) carry theirs.
        if self.aunits == 0 { format!("{s}°") } else { s }
    }
}

/// `12000.0000` -> `12000`, `3.2500` -> `3.25`: trailing zeros of a decimal number dropped.
fn trim_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_owned();
    }
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The short name of an INSUNITS value.
pub fn unit_name(insunits: i64) -> Option<&'static str> {
    Some(match insunits {
        1 => "in",
        2 => "ft",
        3 => "mi",
        4 => "mm",
        5 => "cm",
        6 => "m",
        7 => "km",
        8 => "µin",
        9 => "mil",
        10 => "yd",
        14 => "dm",
        _ => return None,
    })
}

/// The text of a result for the banner and the clipboard.
pub struct Texts {
    pub distance: String,
    pub dx: String,
    pub dy: String,
    pub angle: String,
}

pub fn texts(u: &Units, r: &Result2) -> Texts {
    Texts { distance: u.length(r.distance), dx: u.length(r.dx.abs()), dy: u.length(r.dy.abs()), angle: u.angle(r.angle) }
}

/// The snap under a finger at world point `p` (`aperture` in world units), else `p` itself.
/// The second value is the snap's engine name when one was found.
pub fn snapped(d: &Drawing, space: &cadcraft_engine::doc::Space, frozen: &[String], p: Vec2, aperture: f64) -> (Vec2, Option<&'static str>) {
    match snap::osnap_with_frozen(d, space, p, aperture, SNAPS, None, false, frozen) {
        Some(hit) => (hit.point, Some(hit.name)),
        None => (p, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(lunits: i64, insunits: i64) -> Units {
        Units { lunits, luprec: 2, aunits: 0, auprec: 1, insunits }
    }

    #[test]
    fn the_state_machine_takes_two_points_then_starts_over() {
        let (a, b, c) = (Vec2::new(0.0, 0.0), Vec2::new(3.0, 4.0), Vec2::new(1.0, 1.0));
        assert_eq!(Measure::Off.place(a), Measure::Off);
        let m = Measure::First.place(a);
        assert_eq!(m, Measure::Second(a));
        let m = m.place(b);
        assert_eq!(m, Measure::Done(a, b));
        assert_eq!(m.place(c), Measure::Second(c));
    }

    #[test]
    fn distance_deltas_and_angle() {
        let r = between(Vec2::new(1.0, 1.0), Vec2::new(4.0, 5.0));
        assert!((r.distance - 5.0).abs() < 1e-12);
        assert_eq!((r.dx, r.dy), (3.0, 4.0));
        assert!((r.angle - 53.130_102).abs() < 1e-5);
        // Pointing down-left reads as 225 degrees, not -135.
        assert!((between(Vec2::new(0.0, 0.0), Vec2::new(-1.0, -1.0)).angle - 225.0).abs() < 1e-9);
    }

    #[test]
    fn lengths_carry_the_unit_only_when_plain() {
        assert_eq!(u(2, 4).length(1234.5), "1234.5 mm");
        assert_eq!(u(2, 4).length(12000.0), "12000 mm");
        assert_eq!(u(2, 6).length(2.0), "2 m");
        assert_eq!(u(2, 0).length(2.0), "2");
        assert!(!u(4, 1).length(18.0).contains(" in"));
        assert_eq!(u(2, 4).area(10.0), "10 mm²");
    }

    #[test]
    fn angles_follow_the_drawing_angle_units() {
        assert_eq!(u(2, 0).angle(90.0), "90.0°");
    }
}
