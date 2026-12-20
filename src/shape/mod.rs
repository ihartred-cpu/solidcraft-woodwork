//! Shape run (taper, as the shop's Pytha wizard's Fill run list has it): the picked box
//! cabinets are one run, left to right along the first one's front, and each is built again
//! with the depths that put its front on the run's shape. The back stays straight on the wall:
//! the cabinets keep their seats at the back corners.
//!
//! - Taper fronts to: the run's front runs straight from the leftmost cabinet's depth at its
//!   left to `value` at the right end of the run; each cabinet gets its left and right depth
//!   (`depth`, `depth_right`) from where it stands along the run.
//! - Bow fronts by: the run's front is one arc from the leftmost cabinet's front left corner to
//!   the run's right end at the same depth, its middle `value` out into the room (negative: in
//!   toward the wall). Each cabinet is built at its frontmost point's depth with the arc's
//!   centre and radius from its own front left corner (`bow_x`, `bow_y`, `bow_r`).
//! - Curve run by: every cabinet a slice of one ring (`cabinet::curve`), the run's front an arc
//!   whose middle comes `value` out of the line between its ends (negative: in), its widths
//!   measured along that front. Each cabinet turns the run on by its slice's angle, its back
//!   corners on the ring's back; the run's ends stay on the wall line through the first
//!   cabinet's back left corner.
//! - Square: each cabinet back to one depth, the leftmost's at its left; a curved run is put
//!   back in a straight line from that corner.

use crate::{edit, kit, select, Run};
use serde_json::{json, Value};

#[cfg(test)]
mod tests;

/// The depths at the left and right of each cabinet of a run, `widths` wide left to right,
/// whose front runs straight from `from` at its left end to `to` at its right end (mm).
pub fn taper(widths: &[f64], from: f64, to: f64) -> Vec<[f64; 2]> {
    let total: f64 = widths.iter().sum();
    let mut at = 0.0;
    let mut depths = Vec::new();
    for w in widths {
        let depth = |s: f64| from - (from - to) * s / total;
        depths.push([depth(at), depth(at + w)]);
        at += w;
    }
    depths
}

/// Each cabinet of a run, `widths` wide left to right, `d0` deep at both ends of the run, whose
/// front is one arc with its middle `b` out (negative: in) (mm): its depth at its frontmost
/// point, and its arc's centre (x, y) from its front left corner and radius, negative when the
/// centre is out in the room (`cabinet::input::Input::bow`).
pub fn bow(widths: &[f64], d0: f64, b: f64) -> Vec<[f64; 4]> {
    let total: f64 = widths.iter().sum();
    let half = total / 2.0;
    let ab = b.abs();
    let r = (half * half + ab * ab) / (2.0 * ab);
    // how far the front is out in front of `d0` at `x` along the run (in: negative)
    let sag = |x: f64| b.signum() * ((r * r - (x - half) * (x - half)).max(0.0).sqrt() - (r - ab));
    let mut at = 0.0;
    let mut out = Vec::new();
    for w in widths {
        // the frontmost point: the middle of the run when the front bows out, else an end
        let front = match b > 0.0 {
            true => sag(half.clamp(at, at + w)),
            false => sag(at).max(sag(at + w)),
        };
        let depth = d0 + front;
        // y at x: depth less the run's depth there, (d0 + sag): the centre r behind (out) or in
        // front (in) of the arc's middle, which is b out of d0
        let y = match b > 0.0 {
            true => front - b + r,
            false => front - b - r,
        };
        out.push([depth, half - at, y, b.signum() * r]);
        at += w;
    }
    out
}

/// The ring of a curved run (`curve`), `widths` along its front `d` deep at the run's first
/// cabinet, whose middle comes `b` out of the line between its ends (negative: in) (mm): the
/// front's radius, negative when the centre is out in the room. A half circle at most.
pub fn ring(widths: &[f64], b: f64) -> Result<f64, String> {
    let total: f64 = widths.iter().sum();
    let sag = |r: f64| r * (1.0 - (total / (2.0 * r)).cos());
    let lo = total / std::f64::consts::PI;
    check(
        b != 0.0 && b.abs() <= sag(lo) + 1e-9,
        "Curve run by at most a third of the run's length (a half circle), and not 0",
    )?;
    // the sag falls as the radius grows: halve the gap to the one that gives `b`
    let (mut lo, mut hi) = (lo, total * 1e6);
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        match sag(mid) > b.abs() {
            true => lo = mid,
            false => hi = mid,
        }
    }
    Ok(b.signum() * (lo + hi) / 2.0)
}

/// Where each cabinet of a curved run goes, in the run's plan (x along the run, y toward the
/// wall, from the first cabinet's back left corner): its turn (radians, counter-clockwise) and
/// where its own origin goes. Each is `[w, d]` (along the front, deep) with its slice
/// (`cabinet::curve::Curve`); `r` is the reference front's radius (`ring`).
pub fn on_ring(cabinets: &[([f64; 2], crate::cabinet::Curve)], r: f64) -> Vec<(f64, [f64; 2])> {
    let (sg, rr) = (r.signum(), r.abs());
    let half: Vec<f64> = cabinets.iter().map(|([w, _], _)| w / (2.0 * rr)).collect();
    let sweep: f64 = half.iter().map(|h| 2.0 * h).sum();
    let mut start = 0.0;
    let mut placed = Vec::new();
    let mut centre = [0.0, 0.0];
    for (i, ([_, d], c)) in cabinets.iter().enumerate() {
        let turn = sg * (start + half[i] - sweep / 2.0);
        let (s, k) = turn.sin_cos();
        let rot = |v: [f64; 2]| [k * v[0] - s * v[1], s * v[0] + k * v[1]];
        // the ring's centre in the cabinet's own plan (its origin in the middle of its box)
        let own = [0.0, c.cy - d / 2.0];
        if i == 0 {
            // the first one's back left corner on the origin
            let corner = c.at(c.rb, -c.h);
            let v = rot([corner[0] - own[0], corner[1] - d / 2.0 - own[1]]);
            centre = [-v[0], -v[1]];
        }
        let v = rot(own);
        placed.push((turn, [centre[0] - v[0], centre[1] - v[1]]));
        start += 2.0 * half[i];
    }
    placed
}

/// One cabinet of the run, as read from the design.
struct Member {
    name: String,
    /// Where it stands along the run's direction, mm: its placement's origin.
    along: f64,
    width: f64,
    depth: f64,
    /// A slice of a curved run (`Name_curve_r`): it may stand turned.
    curved: bool,
}

/// Rounded as the plugin writes a length, in the cabinet's own unit.
fn length(mm: f64, scale: f64) -> f64 {
    (mm / scale * 1e6).round() / 1e6
}

pub fn run(params: &Value, run: Run) -> Result<Value, String> {
    let shape = params["shape"].as_str().unwrap_or("taper");
    check(
        matches!(shape, "taper" | "bow" | "curve" | "square"),
        "shape must be taper, bow, curve or square",
    )?;
    let design = run(
        "document.inspect",
        json!({"bodies": false, "timeline": false}),
    )?;
    let names_only = crate::body_names(run)?;
    let bodies = select::picked(params, &design);
    let cabinets: Vec<String> = (names_only["bodies"].as_array().into_iter().flatten())
        .filter_map(|b| b["name"].as_str()?.strip_suffix(" Side L"))
        .map(kit::prefix)
        .collect();
    let (names, _) = select::cabinets_of(&cabinets, &bodies, false);
    check(!names.is_empty(), "pick a board of each cabinet of the run")?;
    let tree = run("component.list", json!({}))?;
    let param = |name: &str, key: &str| -> Option<f64> {
        let id = format!("{}_{key}", kit::prefix(name));
        (design["params"].as_array().into_iter().flatten())
            .find(|p| p["name"] == id.as_str())
            .and_then(|p| p["value"].as_f64())
    };
    // The run's direction: the first cabinet's X (its width) in the world.
    let (_, first, _) = edit::placement(&tree, &names[0])?;
    let axis = [0, 1, 2].map(|r| first[r][0].as_f64().unwrap_or(0.0));
    let toward_wall = [0, 1, 2].map(|r| first[r][1].as_f64().unwrap_or(0.0));
    let origin = [0, 1, 2].map(|r| first[r][3].as_f64().unwrap_or(0.0));
    let mut members = Vec::new();
    for name in &names {
        let (_, matrix, _) = edit::placement(&tree, name)?;
        let at = [0, 1, 2].map(|r| matrix[r][3].as_f64().unwrap_or(0.0));
        let x = [0, 1, 2].map(|r| matrix[r][0].as_f64().unwrap_or(0.0));
        let curved = param(name, "curve_r").is_some_and(|r| r != 0.0);
        check(
            curved || (x[0] * axis[0] + x[1] * axis[1] + x[2] * axis[2] - 1.0).abs() < 1e-6,
            &format!("`{name}` does not face the way the run's first cabinet does: one straight run at a time"),
        )?;
        let (Some(width), Some(depth)) = (param(name, "width"), param(name, "depth")) else {
            return Err(format!("`{name}` has no width or depth parameter"));
        };
        // a curved cabinet's width is along its front arc (its box is narrower or wider)
        let width = match curved {
            true => param(name, "curve_w").unwrap_or(width),
            false => width,
        };
        // a bowed cabinet's depth at its left, where the arc is
        let r = param(name, "bow_r").unwrap_or(0.0);
        let depth = match r != 0.0 {
            true => {
                let (x, y) = (
                    param(name, "bow_x").unwrap_or(0.0),
                    param(name, "bow_y").unwrap_or(0.0),
                );
                depth - (y - r.signum() * (r * r - x * x).max(0.0).sqrt())
            }
            false => depth,
        };
        members.push(Member {
            name: name.clone(),
            along: at[0] * axis[0] + at[1] * axis[1] + at[2] * axis[2],
            width,
            depth,
            curved,
        });
    }
    members.sort_by(|a, b| a.along.total_cmp(&b.along));
    // What each remembers, brought up to date as Edit would.
    let mut todo = Vec::new();
    for member in &members {
        let about = run("component.metadata", json!({"component": member.name}))?;
        let ours = &about["metadata"][edit::KEY];
        check(
            ours["entry"] == "cabinet",
            &format!(
                "`{}` is not a box cabinet: a run is shaped from box cabinets",
                member.name
            ),
        )?;
        let (entry, base) = edit::merge(ours, &json!({}), &design)?;
        todo.push((member.name.clone(), about, entry, base));
    }
    // the value in the run's first cabinet's unit
    let scale = |base: &Value| match base["units"].as_str() {
        Some("in") => 25.4,
        _ => 1.0,
    };
    let from = members[0].depth;
    let widths: Vec<f64> = members.iter().map(|m| m.width).collect();
    // per cabinet: depth, depth at the right (0: square), the bow's centre and radius (0: none),
    // the curve's front radius (0: none) and width along its front, and its width
    let mut ring_r = 0.0;
    let depths: Vec<[f64; 8]> = match shape {
        "taper" => {
            let to = params["value"]
                .as_f64()
                .ok_or("give the depth at the run's right end")?
                * scale(&todo[0].3);
            check(
                to > 0.0 && to < from,
                "Taper fronts to must be shallower than the run's first cabinet",
            )?;
            (taper(&widths, from, to).into_iter())
                .map(|[l, r]| [l, r, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
                .collect()
        }
        "bow" => {
            let b = (params["bow"].as_f64())
                .or(params["value"].as_f64())
                .ok_or("give how far the run's middle bows out")?
                * scale(&todo[0].3);
            let total: f64 = widths.iter().sum();
            check(b != 0.0, "Bow fronts by 0 is a straight run: pick Square")?;
            check(
                b.abs() <= total / 2.0,
                "Bow fronts by at most half the run's length (a half circle)",
            )?;
            check(
                from + b >= 101.6,
                "Bow fronts by: the run's middle would come within 4 in (100 mm) of the wall",
            )?;
            (bow(&widths, from, b).into_iter())
                .map(|[d, x, y, r]| [d, 0.0, x, y, r, 0.0, 0.0, 0.0])
                .collect()
        }
        "curve" => {
            let b = (params["curve"].as_f64())
                .or(params["value"].as_f64())
                .ok_or("give how far the run's middle comes out")?
                * scale(&todo[0].3);
            ring_r = ring(&widths, b)?;
            // the ring's back, shared: each cabinet's front as far before it as it is deep
            let sg = ring_r.signum();
            let back = ring_r.abs() - sg * from;
            (members.iter())
                .map(|m| {
                    let front = back + sg * m.depth;
                    [
                        m.depth,
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        sg * front,
                        m.width * front / ring_r.abs(),
                        0.0,
                    ]
                })
                .collect()
        }
        _ => vec![[from, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]; members.len()],
    };
    // Each built again with its new depths: every check first, so that nothing is deleted for
    // a run that a cabinet would refuse.
    let mut slices = Vec::new();
    for (((name, _, _, base), [left, right, x, y, r, cr, cw, _]), m) in
        todo.iter_mut().zip(&depths).zip(&members)
    {
        let scale = scale(base);
        // a curved cabinet's width along its front; a straight one's, its width again
        base["width"] = json!(length(m.width, scale));
        base["curve_r"] = json!(length(*cr, scale));
        base["curve_w"] = json!(length(*cw, scale));
        if *cr != 0.0 {
            let t = base["thickness"].as_f64().map_or(18.0, |t| t * scale);
            let c = crate::cabinet::Curve::new(*cw, *cr, *left, t, 0.0)
                .map_err(|why| format!("{name}: {why}"))?;
            slices.push(([m.width, *left], c));
        }
        base["depth"] = json!(length(*left, scale));
        base["depth_right"] = json!(length(*right, scale));
        base["bow_x"] = json!(length(*x, scale));
        base["bow_y"] = json!(length(*y, scale));
        base["bow_r"] = json!(length(*r, scale));
        crate::cabinet::checked(base).map_err(|why| format!("{name}: {why}"))?;
    }
    let timeline = run(
        "document.inspect",
        json!({"bodies": false, "timeline": "summary"}),
    )?;
    if params["rebuild_anyway"] != true {
        for (name, _, entry, base) in &todo {
            let (ready, _) = crate::settle(entry, base, &design, run)?;
            let lost = crate::lost(name, entry, &ready, &timeline, run)?;
            if crate::anything_lost(&lost) {
                return Err(format!(
                    "shaping the run would lose what Woodwork did not make in `{name}`: tick Rebuild anyway, or move it out of the cabinet first"
                ));
            }
        }
    }
    let measure = crate::measured(names_only, &names, run)?;
    let count = todo.len();
    let mut shaped = Vec::new();
    for (i, (name, about, entry, base)) in todo.into_iter().enumerate() {
        run(
            "_progress",
            json!({"fraction": i as f64 / count as f64, "message": format!("{name} ({} of {count})", i + 1)}),
        )?;
        let design = run(
            "document.inspect",
            json!({"bodies": false, "timeline": false}),
        )?;
        crate::rebuild(
            &name, &about, &entry, &base, None, &design, &measure, true, run,
        )
        .map_err(|why| format!("{name}: {why}"))?;
        shaped.push(
            json!({"cabinet": name, "depth": base["depth"], "depth_right": base["depth_right"], "bow_r": base["bow_r"], "curve_r": base["curve_r"]}),
        );
    }
    // Placed: round the ring, or in a straight line again when any was curved, from the first
    // cabinet's back left corner, square to the run's direction (its X) and the wall (its Y).
    let corner = |i: usize| -> [f64; 3] {
        let m = &members[i];
        [0, 1, 2].map(|k| origin[k] - axis[k] * m.width / 2.0 + toward_wall[k] * m.depth / 2.0)
    };
    let places: Vec<(f64, [f64; 2])> = match shape {
        "curve" => on_ring(&slices, ring_r),
        _ if members.iter().any(|m| m.curved) => {
            let mut along = 0.0;
            (members.iter().zip(&depths))
                .map(|(m, d)| {
                    let at = (0.0, [along + m.width / 2.0, -d[0] / 2.0]);
                    along += m.width;
                    at
                })
                .collect()
        }
        _ => Vec::new(),
    };
    if !places.is_empty() {
        let start = corner(0);
        for (m, (turn, [x, y])) in members.iter().zip(&places) {
            let (s, k) = turn.sin_cos();
            let along = [0, 1, 2].map(|i| k * axis[i] + s * toward_wall[i]);
            let wall = [0, 1, 2].map(|i| -s * axis[i] + k * toward_wall[i]);
            let at = [0, 1, 2].map(|i| start[i] + x * axis[i] + y * toward_wall[i]);
            let matrix: Vec<Vec<f64>> = (0..3)
                .map(|i| vec![along[i], wall[i], [0.0, 0.0, 1.0][i], at[i]])
                .collect();
            run(
                "occurrence.move",
                json!({"occurrence": format!("{}:1", m.name), "to_matrix": matrix, "move_grounded": true}),
            )?;
        }
    }
    Ok(json!({"shape": shape, "cabinets": shaped}))
}

fn check(ok: bool, message: &str) -> Result<(), String> {
    kit::check(ok, message)
}
