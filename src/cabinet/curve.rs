//! Curve run by: a cabinet that is a slice of a ring, as the shop's Pytha wizard builds a curved
//! run. Its sides are radial (they point at the ring's centre), its front and back are arcs of
//! the ring, and the next cabinet of the run turns on by the slice's angle (`shape::curve`).
//! The fronts are bent onto the front arc, each covering its share of the angle; the drawer
//! boxes and shelves stand in the biggest straight box that fits inside the slice, the box the
//! rest of the cabinet is built in (`Input::w` is its width).
//!
//! ponytail: as the wizard's, the case is cut and assembled by hand: its radial sides take no
//! joints, no pin rows and no slide or hinge plate holes (the drawers' slides want spacers to
//! the radial sides), and the bent back and fronts take no holes either.

use super::Cabinet;
use crate::kit::{mm, Edge};

/// A ring slice's geometry in mm, in the slice's own plan: x across from its middle, y back
/// from its front's frontmost point (the corners when the ring's centre is out in the room).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve {
    /// +1: the ring's centre is behind (the run bulges into the room); -1: in front of it.
    pub sg: f64,
    /// The front arc's radius (the carcass's front) and the back's.
    pub r: f64,
    pub rb: f64,
    /// Half the slice's angle, radians.
    pub h: f64,
    /// The centre's y (its x is 0).
    pub cy: f64,
    pub t: f64,
    /// The straight box inside: between the sides' inside faces (`xa`, `xb`), from behind the
    /// front arc (`y0`) to in front of the back (`y1`).
    pub xa: f64,
    pub xb: f64,
    pub y0: f64,
    pub y1: f64,
}

impl Curve {
    /// A slice `w` long along its front arc, of radius `r` (negative: the centre out in the
    /// room), `d` deep, of boards `t` thick, its back's front face `back_in` before the rear.
    pub fn new(w: f64, r: f64, d: f64, t: f64, back_in: f64) -> Result<Curve, String> {
        let sg = r.signum();
        let r = r.abs();
        let h = w / (2.0 * r);
        if !(h > 0.0 && h < std::f64::consts::FRAC_PI_2) {
            return Err("a curved cabinet's front may span at most a half circle".into());
        }
        let rb = r - sg * d;
        // the sides must not meet before the back: an inch between them at the rear
        if sg > 0.0 && rb * h.sin() < t + 12.7 {
            return Err("the curve is too tight for this depth: the sides would meet".into());
        }
        let cy = match sg > 0.0 {
            true => r,
            false => -r * h.cos(),
        };
        let mut c = Curve {
            sg,
            r,
            rb,
            h,
            cy,
            t,
            xa: 0.0,
            xb: 0.0,
            y0: 0.0,
            y1: 0.0,
        };
        // the biggest straight box inside, as the wizard finds it
        let (r_front, r_back) = (r, c.ring(d - back_in));
        let mut xb = c.at(r, h)[0].abs().max(c.at(rb, h)[0].abs());
        let (mut y0, mut y1) = (0.0, d);
        for _ in 0..6 {
            y0 = [xb, 0.0]
                .map(|x| c.y_on(r_front, x))
                .into_iter()
                .fold(f64::MIN, f64::max);
            y1 = [xb, 0.0]
                .map(|x| c.y_on(r_back, x))
                .into_iter()
                .fold(f64::MAX, f64::min);
            xb = c.inside_x(y0).min(c.inside_x(y1));
        }
        if xb <= 12.7 || y1 - y0 < 100.0 {
            return Err("the curve is too tight for this depth: no room inside".into());
        }
        (c.xa, c.xb, c.y0, c.y1) = (-xb, xb, y0, y1);
        Ok(c)
    }

    /// The ring `depth` behind the carcass's front.
    pub fn ring(&self, depth: f64) -> f64 {
        self.r - self.sg * depth
    }

    /// The point at radius `rho` and angle `phi` from the slice's middle.
    pub fn at(&self, rho: f64, phi: f64) -> [f64; 2] {
        [rho * phi.sin(), self.cy - self.sg * rho * phi.cos()]
    }

    /// Across, square to the radius at `phi`, toward larger angles.
    fn across(&self, phi: f64) -> [f64; 2] {
        [phi.cos(), self.sg * phi.sin()]
    }

    /// y of the ring of radius `rho` at x, on its front half.
    fn y_on(&self, rho: f64, x: f64) -> f64 {
        self.cy - self.sg * (rho * rho - x * x).max(0.0).sqrt()
    }

    /// x of the right side's inside face at y (the left's is its negative).
    fn inside_x(&self, y: f64) -> f64 {
        let (h, t) = (self.h, self.t);
        let (u, a) = ([h.sin(), -self.sg * h.cos()], self.across(h));
        let s = (y - self.cy + t * a[1]) / u[1];
        s * u[0] - t * a[0]
    }

    /// The point at radius `rho` on a side's inside face (`right` or the left).
    pub fn inside(&self, right: bool, rho: f64) -> [f64; 2] {
        let s = (rho * rho - self.t * self.t).max(0.0).sqrt();
        let phi = if right { self.h } else { -self.h };
        let (p, a) = (self.at(s, phi), self.across(phi));
        let k = if right { -self.t } else { self.t };
        [p[0] + k * a[0], p[1] + k * a[1]]
    }

    /// The width of the straight box the cabinet is built in, its sides included.
    pub fn box_w(&self) -> f64 {
        self.xb - self.xa + 2.0 * self.t
    }
}

impl Cabinet<'_> {
    /// A point of the slice's plan as the box's: x from the box's left outside face.
    fn plan(&self, [x, y]: [f64; 2]) -> [String; 2] {
        let c = self.input.curve.as_ref().map_or(0.0, |c| c.xa - c.t);
        [mm(x - c), mm(y)]
    }

    /// The band of the ring between radii `r0` and `r1`, between the sides' inside faces.
    fn band(&self, c: &Curve, part: &str, [r0, r1]: [f64; 2], z: &str, high: &str) {
        let ccw = c.sg > 0.0;
        let centre = self.plan([0.0, c.cy]);
        let outline = [
            (
                self.plan(c.inside(false, r0)),
                Edge::Arc(centre.clone(), ccw),
            ),
            (self.plan(c.inside(true, r0)), Edge::Line),
            (self.plan(c.inside(true, r1)), Edge::Arc(centre, !ccw)),
            (self.plan(c.inside(false, r1)), Edge::Line),
        ];
        self.kit.shape(part, &outline, z, high, None);
    }

    /// The case of a slice: the radial sides to the floor, the bottom and top between them, the
    /// back on the back arc, the plinth board on the arc behind the front, and the shelves.
    pub(super) fn curve_carcass(&self) {
        let Some(c) = self.input.curve else {
            return;
        };
        let Cabinet { kit, et, eh, .. } = self;
        let name = &kit.name;
        let t = c.t;
        let zero = mm(0.0);
        for (part, phi, k) in [("Side L", -c.h, t), ("Side R", c.h, -t)] {
            let (a, b) = (c.at(c.r, phi), c.at(c.rb, phi));
            let across = c.across(phi);
            let off = |p: [f64; 2]| [p[0] + k * across[0], p[1] + k * across[1]];
            let outline = [
                (self.plan(a), Edge::Line),
                (self.plan(b), Edge::Line),
                (self.plan(off(b)), Edge::Line),
                (self.plan(off(a)), Edge::Line),
            ];
            kit.shape(part, &outline, &zero, eh, None);
            kit.bare(&format!("{name} {part}"));
        }
        let plinth = self.input.plinth;
        let d = self.input.d;
        let (z_bottom, z_top) = (mm(plinth), format!("{eh} - {et}"));
        self.band(&c, "Bottom", [c.r, c.rb], &z_bottom, et);
        self.band(&c, "Top", [c.r, c.rb], &z_top, et);
        let back_in = super::GROOVE_INSET + self.input.bt;
        let back_z = mm(plinth + t);
        let back_h = format!("{eh} - {} - {et}", mm(plinth + t));
        let back = [c.ring(d - back_in), c.ring(d - super::GROOVE_INSET)];
        self.band(&c, "Back", back, &back_z, &back_h);
        kit.bare(&format!("{name} Back"));
        if plinth > 0.0 {
            let s = self.input.plinth_setback;
            self.band(&c, "Plinth", [c.ring(s), c.ring(s + t)], &zero, &mm(plinth));
        }
        // shelves: straight boards in the box inside, evenly up the inside
        let n = self.input.shelves as usize;
        if self.input.drawers == 0.0 && n > 0 {
            let inner = format!("({eh} - {} - 2*{et})", mm(plinth));
            for k in 1..=n {
                let z = format!(
                    "{} + {et} + ({inner} - {n}*{et}) * {k} / {} + ({k} - 1)*{et}",
                    mm(plinth),
                    n + 1
                );
                let corner = [et.clone(), mm(c.y0 + 2.0), z];
                let size = [
                    format!("{} - 2*{et}", self.ew),
                    mm(c.y1 - c.y0 - 2.0),
                    et.clone(),
                ];
                kit.panel(
                    &format!("Shelf {k}"),
                    [&corner[0], &corner[1], &corner[2]],
                    [&size[0], &size[1], &size[2]],
                    None,
                );
            }
        }
    }

    /// The angle (degrees) a point `x` along the box's width stands at on the front arc: the
    /// box's width spread over the slice's angle, as the wizard lays the fronts out.
    fn angle(&self, c: &Curve, x: &str) -> String {
        let h = c.h.to_degrees();
        format!("({} + {} * ({x}) / {})", -h, 2.0 * h, self.ew)
    }

    /// A point on the ring `off` in front of the carcass's front (negative: behind), at the
    /// angle of `x` along the box, in the box's plan, as expressions.
    pub(super) fn on_ring(&self, c: &Curve, x: &str, off: &str) -> [String; 2] {
        let rho = format!("({} - {} * ({off}))", mm(c.r), c.sg);
        let phi = self.angle(c, x);
        let x0 = c.xa - c.t;
        [
            format!("{rho} * sin({phi}) - {}", mm(x0)),
            format!("{} - {} * {rho} * cos({phi})", mm(c.cy), c.sg),
        ]
    }

    /// A bent front on the slice's front arc: from `lo`, `size` wide along the box, spread over
    /// its share of the angle, its ends radial. It takes no holes (`Kit::bare`).
    pub(super) fn curve_front(&self, c: &Curve, body: &str, lo: [&str; 3], size: [&str; 3]) {
        let x1 = format!("{} + {}", lo[0], size[0]);
        let back = format!("{} + {}", lo[1], size[1]);
        let ccw = c.sg > 0.0;
        let centre = self.plan([0.0, c.cy]);
        let outline = [
            (
                self.on_ring(c, lo[0], lo[1]),
                Edge::Arc(centre.clone(), ccw),
            ),
            (self.on_ring(c, &x1, lo[1]), Edge::Line),
            (self.on_ring(c, &x1, &back), Edge::Arc(centre, !ccw)),
            (self.on_ring(c, lo[0], &back), Edge::Line),
        ];
        self.kit.shape(body, &outline, lo[2], size[2], None);
        self.kit.bare(&format!("{} {body}", self.kit.name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slice_has_radial_sides_and_a_straight_box_inside() {
        // 600 along a 1500 front arc, 560 deep, centre behind: the sides meet the back arc
        let c = Curve::new(600.0, 1500.0, 560.0, 19.0, 25.0).unwrap();
        assert!((c.rb - 940.0).abs() < 1e-9 && (c.h - 0.2).abs() < 1e-12);
        // the front's middle at y 0, its corners behind it
        assert!(c.at(c.r, 0.0)[1].abs() < 1e-9 && c.at(c.r, c.h)[1] > 0.0);
        // a side's inside face is a board's thickness from its radial line, all along it
        for rho in [c.rb, c.r] {
            let p = c.inside(true, rho);
            let (u, a) = ([c.h.sin(), -c.h.cos()], c.across(c.h));
            let q = [p[0], p[1] - c.cy];
            assert!(((q[0] * a[0] + q[1] * a[1]) + 19.0).abs() < 1e-9);
            assert!((q[0] * u[0] + q[1] * u[1] - (rho * rho - 361.0).sqrt()).abs() < 1e-9);
        }
        // the box inside clears both sides and both arcs
        assert!(c.xb > 0.0 && (c.xa + c.xb).abs() < 1e-9);
        assert!(c.xb <= c.inside_x(c.y0) + 1e-9 && c.xb <= c.inside_x(c.y1) + 1e-9);
        assert!(c.y0 >= c.y_on(c.r, c.xb) - 1e-9 && c.y1 <= c.y_on(c.ring(535.0), 0.0) + 1e-9);
        // bent round the room: the centre in front, the corners at y 0
        let c = Curve::new(600.0, -1500.0, 560.0, 19.0, 25.0).unwrap();
        assert!(c.at(c.r, c.h)[1].abs() < 1e-9 && c.at(c.r, 0.0)[1] > 0.0);
        assert!(c.box_w() > 600.0);
        // too tight: the sides would meet before the back
        assert!(Curve::new(600.0, 600.0, 560.0, 19.0, 25.0).is_err());
    }
}
