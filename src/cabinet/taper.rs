//! Taper fronts to: a cabinet whose right side is shallower than its left, the back straight on
//! the wall and the front on the slant between the two front corners (a tapered run, as the
//! shop's Pytha wizard builds it). The carcass is built square at the left side's depth; then
//! the sides, bottom, top and shelves are cut back to the slant (`taper`), the boards along the
//! front (the top's front rail, the stretcher under the drawers, the plinth) are made on the
//! slant (`slab`), and the fronts, built square along the slant's length, are turned onto it
//! with their holes in them. The drawer boxes, their slides and the shelf pins stand behind the
//! shallow right end, square (`eiy`, `eshelf_in`).
//!
//! Bow fronts by: a cabinet whose front is an arc (a bowed run, one arc across the run, the back
//! straight on the wall). The same square build at the frontmost point's depth, with the arc
//! (`Bow`) for the slant: the carcass is cut back to it, the boards along the front are bands
//! of the arc, and the fronts are made bent, a band between two arcs with their ends square to
//! the arc (`bent`). A bent front is bought or pressed, not cut flat: it takes no holes.

use super::Cabinet;
use crate::kit::{mm, Edge};
use serde_json::json;

/// Bow fronts by: the arc of a bowed cabinet's front, as parameters of the cabinet, from the
/// front left corner of its square box: centre (`x`, `y`) and radius `r`, negative when the
/// centre is out in the room (`out` false: the front bends in).
pub(super) struct Bow {
    pub x: String,
    pub y: String,
    pub r: String,
    pub out: bool,
    /// How far behind the frontmost point the deepest-in one is: where the square inside starts.
    pub delta: String,
}

impl Bow {
    /// The radius of the arc `off` behind the front (negative: in front of it).
    fn radius(&self, off: &str) -> String {
        match self.out {
            true => format!("({} - ({off}))", self.r),
            false => format!("(({off}) - {})", self.r),
        }
    }

    /// The y of the arc of `radius` at `x`.
    fn y_at(&self, radius: &str, x: &str) -> String {
        let root = format!(
            "sqrt({radius} * {radius} - (({x}) - {0}) * (({x}) - {0}))",
            self.x
        );
        match self.out {
            true => format!("({} - {root})", self.y),
            false => format!("({} + {root})", self.y),
        }
    }

    /// The point where the radius through `p` (on the arc of radius `from`) meets the arc of
    /// radius `to`.
    fn along_radius(&self, [x, y]: &[String; 2], from: &str, to: &str) -> [String; 2] {
        [
            format!("{0} + (({x}) - {0}) * {to} / {from}", self.x),
            format!("{0} + (({y}) - {0}) * {to} / {from}", self.y),
        ]
    }

    /// The arc's sense from left to right: counter-clockwise when its centre is behind.
    fn left_to_right(&self) -> bool {
        self.out
    }
}

impl Cabinet<'_> {
    /// How far behind the left front corner the slanted front is at `x` (from the left side's
    /// outside face); 0 on a square cabinet.
    pub(super) fn slant(&self, x: &str) -> String {
        match (&self.taper, &self.bow) {
            (Some([delta, _]), _) => format!("({delta}) * ({x}) / {}", self.ew),
            (None, Some(bow)) => bow.y_at(&bow.radius(&mm(0.0)), x),
            (None, None) => mm(0.0),
        }
    }

    /// Whether the front is tapered or bowed.
    pub(super) fn shaped(&self) -> bool {
        self.taper.is_some() || self.bow.is_some()
    }

    /// How far the square inside starts behind the front: the taper, or the bow's deepest-in
    /// point; `None` on a square cabinet.
    pub(super) fn delta(&self) -> Option<String> {
        match (&self.taper, &self.bow, &self.input.curve) {
            (Some([delta, _]), ..) => Some(delta.clone()),
            (None, Some(bow), _) => Some(bow.delta.clone()),
            (None, None, Some(c)) => Some(mm(c.y0)),
            (None, None, None) => None,
        }
    }

    /// `y` moved back to the slant at `x`: as it is on a square cabinet.
    pub(super) fn on_slant(&self, y: &str, x: &str) -> String {
        match self.shaped() {
            true => format!("{y} + {}", self.slant(x)),
            false => y.to_string(),
        }
    }

    /// `length` less the slant at `x`: as it is on a square cabinet.
    pub(super) fn less_slant(&self, length: &str, x: &str) -> String {
        match self.shaped() {
            true => format!("{length} - {}", self.slant(x)),
            false => length.to_string(),
        }
    }

    /// A length square to the slant as a length along Y: longer by the slant's secant.
    /// ponytail: unchanged on a bowed cabinet (a joint's run along a side, close enough on a
    /// gentle bow).
    pub(super) fn across(&self, length: &str) -> String {
        match &self.taper {
            Some([_, l]) => format!("({length}) * {l} / {}", self.ew),
            None => length.to_string(),
        }
    }

    /// The width the fronts share: along the slant on a tapered cabinet.
    pub(super) fn efw(&self) -> String {
        match &self.taper {
            Some([_, l]) => l.clone(),
            None => self.ew.clone(),
        }
    }

    /// Where the square inside starts (the drawer boxes, the slides, the pin rows): behind the
    /// shallow right end on a tapered cabinet.
    pub(super) fn eiy(&self) -> String {
        match self.delta() {
            Some(delta) => format!("({} + {delta})", self.ein),
            None => self.ein.clone(),
        }
    }

    /// The square inside's depth, from `eiy` to the back.
    pub(super) fn eshelf_in(&self) -> String {
        if let Some(c) = &self.input.curve {
            return mm(c.y1 - c.y0);
        }
        match self.delta() {
            Some(delta) => format!("({} - {delta})", self.eshelf_d),
            None => self.eshelf_d.clone(),
        }
    }

    /// A point of a front, built square along X, where it stands once turned onto the slant
    /// (about the left front corner); on a bowed one, where it is bent onto the arc. Unchanged on
    /// a square cabinet.
    pub(super) fn turned(&self, x: &str, y: &str) -> [String; 2] {
        if self.bow.is_some() {
            return [x.to_string(), format!("{y} + {}", self.slant(x))];
        }
        if let Some(c) = &self.input.curve {
            return self.on_ring(c, x, y);
        }
        match &self.taper {
            Some([delta, l]) => {
                let (c, s) = (format!("({} / {l})", self.ew), format!("({delta} / {l})"));
                [
                    format!("({x}) * {c} - ({y}) * {s}"),
                    format!("({x}) * {s} + ({y}) * {c}"),
                ]
            }
            None => [x.to_string(), y.to_string()],
        }
    }

    /// A board along the slanted front: from `x0`, `wide` along X, its front face `off` behind
    /// the slant and `deep` from front to back (both square to the slant), from `z` up `high`.
    /// Its ends are square to the cabinet's front, so they butt the sides.
    pub(super) fn slab(
        &self,
        part: &str,
        [x0, wide]: [&str; 2],
        [off, deep]: [&str; 2],
        z: &str,
        high: &str,
    ) {
        let x1 = format!("{x0} + {wide}");
        if let Some(bow) = &self.bow {
            // a band of the arc, its ends square to the cabinet's front
            let (ro, rb) = (bow.radius(off), bow.radius(&format!("{off} + {deep}")));
            let p = |r: &str, x: &str| [x.to_string(), bow.y_at(r, x)];
            let ccw = bow.left_to_right();
            let centre = [bow.x.clone(), bow.y.clone()];
            let outline = [
                (p(&ro, x0), Edge::Arc(centre.clone(), ccw)),
                (p(&ro, &x1), Edge::Line),
                (p(&rb, &x1), Edge::Arc(centre, !ccw)),
                (p(&rb, x0), Edge::Line),
            ];
            return self.kit.shape(part, &outline, z, high, None);
        }
        let front = |x: &str| format!("{} + {}", self.slant(x), self.across(off));
        let back = |x: &str| format!("{} + {}", front(x), self.across(deep));
        let outline = [
            [x0.to_string(), front(x0)],
            [x1.clone(), front(&x1)],
            [x1.clone(), back(&x1)],
            [x0.to_string(), back(x0)],
        ];
        self.kit.prism(part, &outline, z, high, None);
    }

    /// The end of a tapered build: the carcass cut back to the slant, and the fronts turned onto
    /// it, after their holes are cut (`Kit::later`).
    pub(super) fn taper(&self) {
        if let Some(bow) = &self.bow {
            return self.bow(bow);
        }
        let Some([delta, _]) = &self.taper else {
            return;
        };
        let Cabinet { kit, ew, eh, .. } = self;
        let name = &kit.name;
        // Everything in front of the slant, a little past both sides, through the whole height.
        let targets = self.carcass_boards();
        let (out, far) = (mm(1.0), mm(1000.0));
        let x1 = format!("{ew} + {out}");
        let outline = [
            [format!("-{out}"), format!("-{far}")],
            [x1.clone(), format!("-{far}")],
            [x1.clone(), self.slant(&x1)],
            [format!("-{out}"), self.slant(&format!("-{out}"))],
        ];
        kit.prism(
            "taper",
            &outline,
            "-1 mm",
            &format!("{eh} + 2 mm"),
            Some(&targets),
        );
        // The fronts, each a board or a frame's boards, turned about the left front corner.
        let bodies: Vec<String> = (self.fronts.borrow().iter())
            .flat_map(|part| kit.targets(part))
            .collect();
        if bodies.is_empty() {
            return;
        }
        let zero = mm(0.0);
        kit.later((
            "solid.move",
            json!({
                "bodies": bodies, "axis": [0, 0, 1],
                "angle": format!("atan({delta} / {ew})"),
                "origin": kit.at(&zero, &zero, &zero),
                "name": format!("{name} fronts on the slant"),
            }),
        ));
    }

    /// The end of a bowed build: the carcass cut back to the arc (the fronts are made bent).
    fn bow(&self, bow: &Bow) {
        let Cabinet { kit, ew, eh, .. } = self;
        let targets = self.carcass_boards();
        let (out, far) = (mm(1.0), mm(1000.0));
        let (x0, x1) = (format!("-{out}"), format!("{ew} + {out}"));
        let r = bow.radius(&mm(0.0));
        let outline = [
            ([x0.clone(), format!("-{far}")], Edge::Line),
            ([x1.clone(), format!("-{far}")], Edge::Line),
            (
                [x1.clone(), bow.y_at(&r, &x1)],
                Edge::Arc([bow.x.clone(), bow.y.clone()], !bow.left_to_right()),
            ),
            ([x0.clone(), bow.y_at(&r, &x0)], Edge::Line),
        ];
        let height = format!("{eh} + 2 mm");
        kit.shape("bow", &outline, "-1 mm", &height, Some(&targets));
    }

    /// The boards cut back to a tapered or bowed front.
    fn carcass_boards(&self) -> Vec<String> {
        let name = &self.kit.name;
        (self.kit.bodies())
            .into_iter()
            .filter(|b| {
                let part = b.strip_prefix(&format!("{name} ")).unwrap_or_default();
                matches!(part, "Side L" | "Side R" | "Bottom" | "Top") || part.starts_with("Shelf ")
            })
            .collect()
    }

    /// A bent front: the band between the arc `lo`'s y in front of the carcass's and the one a
    /// front thick behind it, from `lo`'s x `size`'s x wide (at its face), its ends square to
    /// the arc. A bent part takes no holes (`Kit::bare`): the shop presses or buys it.
    pub(super) fn bent(&self, body: &str, lo: [&str; 3], size: [&str; 3]) {
        let Some(bow) = &self.bow else {
            return;
        };
        let (ro, rb) = (
            bow.radius(lo[1]),
            bow.radius(&format!("{} + {}", lo[1], size[1])),
        );
        let x1 = format!("{} + {}", lo[0], size[0]);
        let p0 = [lo[0].to_string(), bow.y_at(&ro, lo[0])];
        let p1 = [x1.clone(), bow.y_at(&ro, &x1)];
        let (q0, q1) = (
            bow.along_radius(&p0, &ro, &rb),
            bow.along_radius(&p1, &ro, &rb),
        );
        let ccw = bow.left_to_right();
        let centre = [bow.x.clone(), bow.y.clone()];
        let outline = [
            (p0, Edge::Arc(centre.clone(), ccw)),
            (p1, Edge::Line),
            (q1, Edge::Arc(centre, !ccw)),
            (q0, Edge::Line),
        ];
        self.kit.shape(body, &outline, lo[2], size[2], None);
        self.kit.bare(&format!("{} {body}", self.kit.name));
    }
}
