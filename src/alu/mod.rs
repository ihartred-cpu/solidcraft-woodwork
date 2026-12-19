//! Narrow aluminum frame doors, bought from Element Designs (`front_style` aluminum): profiles
//! AF016 and AF017 from their AF Doors technical manual (v3.26). The vendor makes the frame,
//! glazes it and machines the hinge openings, so the door is drawn and ordered, never cut or
//! drilled: four frame models round a 4 mm insert, and one order line per door in the cut list.
//! The cabinet's hinge plates are drilled where Element puts the cups: 3-1/2 in from the door's
//! ends, as many as its chart asks for the door's height and weight.

use crate::kit::{mm, Kit};
use serde_json::Value;

/// A profile: its key, face width (Blum's RB) and depth in mm, what the insert is less than the
/// door each way (in), the back of the frame to the front of the insert (mm) and its weight
/// (lb per linear foot). The insert allowance is the profile page's: the manual's subtract table
/// (p.25) is shifted a row and disagrees.
pub struct Profile {
    pub key: &'static str,
    pub face: f64,
    pub depth: f64,
    pub less_in: f64,
    pub insert_back: f64,
    pub lb_ft: f64,
}

// ponytail: AF017's insert sits in an undimensioned slot; 5.5 mm behind the face is assumed.
pub const PROFILES: [Profile; 2] = [
    Profile {
        key: "AF016",
        face: 20.5,
        depth: 21.0,
        less_in: 0.5,
        insert_back: 9.5,
        lb_ft: 0.214,
    },
    Profile {
        key: "AF017",
        face: 20.5,
        depth: 21.0,
        less_in: 1.345,
        insert_back: 5.5,
        lb_ft: 0.217,
    },
];

/// The frame finishes (manual p.14): key, name and Element's code. Gunmetal black, the shop's
/// usual, is not on the AF016 card, so its order line asks for the code.
pub const FINISHES: [(&str, &str, &str); 11] = [
    ("gunmetal", "Gunmetal black", ""),
    ("N", "Natural anodized", "N"),
    ("S", "Brushed stainless", "S"),
    ("GR", "Graphite", "GR"),
    ("AS", "Arctic silver", "AS"),
    ("LB", "Luxe bronze", "LB"),
    ("X", "Onyx black matte", "X"),
    ("GLD", "Gold", "GLD"),
    ("MB", "Modern brass", "MB"),
    ("BZM", "Bronze matte", "BZM"),
    ("B", "Black", "B"),
];

/// The inserts (manual pp.17-20): key, name and weight in lb per square foot (p.25: 4 mm glass
/// 2.05; resin, acrylic and metal 1.0).
// ponytail: leather has no weight in the manual; 1.0 is assumed, as acrylic.
pub const INSERTS: [(&str, &str, f64); 12] = [
    ("satin", "Satin glass", 2.05),
    ("clear", "Clear glass", 2.05),
    ("low_iron", "Low-iron clear glass", 2.05),
    ("grey", "Grey glass", 2.05),
    ("bronze", "Bronze glass", 2.05),
    ("reeded", "Reeded glass", 2.05),
    ("backpainted", "Backpainted glass", 2.05),
    ("mirror", "Mirror", 2.05),
    ("resin", "Architectural resin", 1.0),
    ("acrylic", "Solid acrylic", 1.0),
    ("leather", "Recycled leather", 1.0),
    ("mesh", "Wire mesh", 1.0),
];

/// Element's cup centres from the door's ends, mm (3-1/2 in, p.23).
pub const CUP_FROM_END: f64 = 88.9;

/// The hinge for a narrow aluminum frame (Element p.22, Blum's narrow aluminum hinge sheet):
/// CLIP top BLUMOTION 95 degrees, 15 mm overlay, on the cabinet's CLIP plates.
pub const HINGE: &str = "Hinge, narrow aluminum frame, Blum CLIP top BLUMOTION 95 (H71B950A)";

/// A cabinet's aluminum frame doors: the profile, finish and insert keys, and how many hinges
/// each door takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alu {
    pub profile: &'static str,
    pub finish: &'static str,
    pub insert: &'static str,
    pub hinges: usize,
}

/// The profile of a key; AF016 for any other.
pub fn profile(key: &str) -> &'static Profile {
    PROFILES
        .iter()
        .find(|p| p.key == key)
        .unwrap_or(&PROFILES[0])
}

/// A door's weight in lb, `w` by `h` mm (Element p.25): its frame by the foot, 0.23 lb of
/// hardware and its insert by the square foot.
pub fn weight(p: &Profile, insert: &str, w: f64, h: f64) -> f64 {
    let z = INSERTS.iter().find(|i| i.0 == insert).map_or(2.05, |i| i.2);
    let (w, h) = (w / 25.4, h / 25.4);
    let inside = (w - p.less_in).max(0.0) * (h - p.less_in).max(0.0);
    (2.0 * w + 2.0 * h) / 12.0 * p.lb_ft + 0.23 + inside / 144.0 * z
}

/// How many hinges a door `w` by `h` mm takes: Element's chart (p.24) by height and by weight,
/// whichever wants more: 2 to 5 up to 35-1/2, 63, 84 and 96 in, and 15, 30, 45 and 60 lb.
pub fn hinges(p: &Profile, insert: &str, w: f64, h: f64) -> usize {
    let band = |v: f64, limits: [f64; 4]| 2 + limits.iter().filter(|&&l| v > l + 1e-6).count();
    let by_height = band(h / 25.4, [35.5, 63.0, 84.0, 96.0]);
    let by_weight = band(weight(p, insert, w, h), [15.0, 30.0, 45.0, 60.0]);
    by_height.max(by_weight)
}

/// The cabinet's aluminum frame doors (`front_style` aluminum), `w` by `h` mm each, from the
/// fields `alu_profile`, `alu_finish` and `alu_insert`: `None` for any other front style.
/// Element makes them 5-1/2 to 96 in either way, up to 16 sq ft and 60 lb.
pub fn parse(p: &Value, w: f64, h: f64) -> Result<Option<Alu>, String> {
    if p.get("front_style").and_then(Value::as_str) != Some("aluminum") {
        return Ok(None);
    }
    let pick = |field: &str, keys: &[&'static str], default: &'static str| {
        let v = p.get(field).and_then(Value::as_str).unwrap_or(default);
        let key = keys.iter().find(|k| **k == v).copied();
        key.ok_or(format!("{field} must be one of {}", keys.join(", ")))
    };
    let profiles: Vec<&str> = PROFILES.iter().map(|p| p.key).collect();
    let finishes: Vec<&str> = FINISHES.iter().map(|f| f.0).collect();
    let inserts: Vec<&str> = INSERTS.iter().map(|i| i.0).collect();
    let profile_key = pick("alu_profile", &profiles, "AF016")?;
    let finish = pick("alu_finish", &finishes, "gunmetal")?;
    let insert = pick("alu_insert", &inserts, "satin")?;
    let (lo, hi) = (139.7, 2438.4);
    if w.min(h) < lo - 1e-6 || w.max(h) > hi + 1e-6 {
        return Err(format!(
            "aluminum frame doors are made 5-1/2 to 96 in either way: these are {w:.0} x {h:.0} mm; change the cabinet, the door count, or Front style"
        ));
    }
    if w * h / (25.4 * 25.4 * 144.0) > 16.0 + 1e-6 {
        return Err(
            "aluminum frame doors are made up to 16 sq ft: more doors, or a smaller cabinet".into(),
        );
    }
    let pr = profile(profile_key);
    if weight(pr, insert, w, h) > 60.0 + 1e-6 {
        return Err("an aluminum frame door over 60 lb is off Element's hinge chart: more doors, or a lighter insert".into());
    }
    Ok(Some(Alu {
        profile: profile_key,
        finish,
        insert,
        hinges: hinges(pr, insert, w, h),
    }))
}

/// The cups' heights on a door from `z0` up to `z1`: `CUP_FROM_END` from each end and the rest
/// evenly between, `n` in all. Off the pins' grid: the vendor machines them where its chart says.
pub fn cups(z0: &str, z1: &str, n: usize) -> Vec<String> {
    let end = mm(CUP_FROM_END);
    let gap = format!("({z1} - ({z0}) - 2*{end})");
    (0..n.max(2))
        .map(|k| format!("{z0} + {end} + {gap} * {k} / {}", n.max(2) - 1))
        .collect()
}

/// The frame's four bars, as models (`<part> alu stile L`, `stile R`, `rail bottom`, `rail
/// top`: aluminum, not boards), the stiles the door's height and the rails between them; its
/// back face where the door's would be, so it stands what it is deeper than a board proud of the
/// other fronts. The insert, `<part> <profile> <finish> <insert> glass`, in a channel cut out of
/// the bars: the door less the profile's allowance each way, `fittings::GLASS_T` thick, its front
/// face the profile's `insert_back` before the back. `lo` and `size` as `fittings::front`'s, the
/// thickness along Y.
pub fn front(kit: &Kit, part: &str, lo: [&str; 3], size: [&str; 3], alu: &Alu) {
    let p = profile(alu.profile);
    let [x0, y0, z0] = lo;
    let [w, t, h] = size;
    let (face, depth) = (mm(p.face), mm(p.depth));
    let back = format!("{y0} + {t}");
    let y = format!("{back} - {depth}");
    let inner = format!("{w} - 2*{face}");
    let bars = [
        (
            "stile L",
            x0.to_string(),
            z0.to_string(),
            face.clone(),
            h.to_string(),
        ),
        (
            "stile R",
            format!("{x0} + {w} - {face}"),
            z0.to_string(),
            face.clone(),
            h.to_string(),
        ),
        (
            "rail bottom",
            format!("{x0} + {face}"),
            z0.to_string(),
            inner.clone(),
            face.clone(),
        ),
        (
            "rail top",
            format!("{x0} + {face}"),
            format!("{z0} + {h} - {face}"),
            inner,
            face.clone(),
        ),
    ];
    let mut targets = Vec::new();
    for (bar, x, z, sx, sz) in &bars {
        let name = format!("{part} alu {bar}");
        kit.model(&name, [x, &y, z], [sx, &depth, sz]);
        targets.push(format!("{} {name}", kit.name));
    }
    let less = mm(p.less_in * 25.4);
    let glass = mm(crate::fittings::GLASS_T);
    let corner = kit.at(
        &format!("{x0} + {less}/2"),
        &format!("{back} - {}", mm(p.insert_back)),
        &format!("{z0} + {less}/2"),
    );
    let (iw, ih) = (format!("{w} - {less}"), format!("{h} - {less}"));
    let insert_size = [iw.as_str(), &glass, &ih];
    kit.panel_at(
        &format!("{part} alu channel"),
        corner.clone(),
        insert_size,
        Some(&targets),
    );
    let insert = format!("{part} {} {} {} glass", alu.profile, alu.finish, alu.insert);
    kit.panel_at(&insert, corner, insert_size, None);
}

/// Whether a body is an aluminum frame's bar (`front`): a model, not a board.
pub fn is_bar(body: &str) -> bool {
    [
        " alu stile L",
        " alu stile R",
        " alu rail bottom",
        " alu rail top",
    ]
    .iter()
    .any(|end| body.ends_with(end))
}

/// An aluminum frame door's insert (`front`): the door's name, and its profile, finish and
/// insert keys, from `<door> <profile> <finish> <insert> glass`.
pub fn insert(body: &str) -> Option<(&str, &'static Profile, &str, &str)> {
    let rest = body.strip_suffix(" glass")?;
    let (rest, insert) = rest.rsplit_once(' ')?;
    let (rest, finish) = rest.rsplit_once(' ')?;
    let (door, key) = rest.rsplit_once(' ')?;
    let p = PROFILES.iter().find(|p| p.key == key)?;
    let known = FINISHES.iter().any(|f| f.0 == finish) && INSERTS.iter().any(|i| i.0 == insert);
    known.then_some((door, p, finish, insert))
}

/// A length in inches to the nearest 1/16, as Element's order sheet has them: `15-3/4 in`.
pub fn inches(v: f64) -> String {
    let sixteenths = (v / 25.4 * 16.0).round() as i64;
    let (whole, mut num) = (sixteenths / 16, sixteenths % 16);
    if num == 0 {
        return format!("{whole} in");
    }
    let mut den = 16;
    while num % 2 == 0 {
        (num, den) = (num / 2, den / 2);
    }
    match whole {
        0 => format!("{num}/{den} in"),
        _ => format!("{whole}-{num}/{den} in"),
    }
}

/// An aluminum frame door's order line from its insert's size `iw` by `ih` mm: the door's size
/// (the insert's plus the allowance), the profile, finish, insert and its size, and the hinge
/// count Element preps it for. Doors alike share a line.
pub fn order(p: &Profile, finish: &str, insert: &str, iw: f64, ih: f64) -> (String, usize) {
    let less = p.less_in * 25.4;
    let (w, h) = (iw + less, ih + less);
    let finish = match FINISHES.iter().find(|f| f.0 == finish) {
        Some((_, name, "")) => format!("{name} (confirm the code)"),
        Some((_, name, code)) => format!("{name} ({code})"),
        None => finish.to_string(),
    };
    let insert_name = INSERTS
        .iter()
        .find(|i| i.0 == insert)
        .map_or(insert, |i| i.1);
    let n = hinges(p, insert, w, h);
    let item = format!(
        "Aluminum frame door, Element Designs {}, {} x {}, {finish}, insert {insert_name} 4 mm {} x {}, hinge prep for {n}, cup centres {} from the ends",
        p.key,
        inches(w),
        inches(h),
        inches(iw),
        inches(ih),
        inches(CUP_FROM_END),
    );
    (item, n)
}

#[cfg(test)]
mod tests;
