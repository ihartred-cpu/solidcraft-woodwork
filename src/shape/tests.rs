use super::*;
use serde_json::json;

#[test]
fn a_taper_runs_straight_across_the_cabinets() {
    // three cabinets, 600 + 900 + 600 wide, from 600 deep at the left to 300 at the right
    let d = taper(&[600.0, 900.0, 600.0], 600.0, 300.0);
    assert_eq!(d.len(), 3);
    assert_eq!(d[0], [600.0, 600.0 - 300.0 * 600.0 / 2100.0]);
    // each cabinet starts where the one before it ends
    assert_eq!(d[1][0], d[0][1]);
    assert_eq!(d[2][0], d[1][1]);
    assert!((d[2][1] - 300.0).abs() < 1e-9);
}

/// A design of box cabinets `(name, x, width, depth)` in mm side by side along X, each made with
/// `spec` (and its own name and sizes), and every command the run sends kept in `called`.
fn run_of<'a>(
    cabinets: &'a [(&'a str, f64, f64, f64)],
    spec: &'a Value,
    called: &'a mut Vec<(String, Value)>,
) -> impl FnMut(&str, Value) -> Result<Value, String> + 'a {
    let mut components = vec![json!({"id": 0, "name": "Untitled", "parent": null,
        "features": [], "sketches": [], "construction": [], "bodies": [], "occurrences": []})];
    let mut params = Vec::new();
    let mut bodies = Vec::new();
    for (i, (name, x, w, d)) in cabinets.iter().enumerate() {
        let id = i as u64 * 10 + 1;
        let at = json!([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [x, 0, 0, 1]]);
        components.push(json!({"id": id, "name": name, "parent": 0, "features": [],
            "sketches": [], "construction": [], "bodies": [],
            "occurrences": [{"id": id + 1, "parent": 0, "transform": at, "grounded": true}]}));
        params.push(json!({"name": format!("{name}_width"), "value": w}));
        params.push(json!({"name": format!("{name}_depth"), "value": d}));
        for part in ["Side L", "Side R"] {
            bodies.push(json!({"name": format!("{name} {part}"),
                "bbox": {"min": [x - w / 2.0, -d / 2.0, 0.0], "max": [x + w / 2.0, d / 2.0, 720.0]}}));
        }
    }
    let tree = json!({"active": 0, "active_path": [], "components": components});
    let picked: Vec<Value> = (cabinets.iter())
        .map(|(name, ..)| json!({"name": format!("{name} Side L")}))
        .collect();
    move |command: &str, args: Value| {
        called.push((command.to_string(), args.clone()));
        Ok(match command {
            "document.inspect" => {
                json!({"selection": picked, "params": params, "timeline": [], "bodies": []})
            }
            "inspect.measure" => json!({"bodies": bodies}),
            "component.metadata" => {
                let name = args["component"].as_str().unwrap_or_default();
                let (_, _, w, d) = cabinets
                    .iter()
                    .find(|c| c.0 == name)
                    .copied()
                    .unwrap_or_default();
                let mut p = spec.clone();
                p["width"] = json!(w);
                p["depth"] = json!(d);
                json!({"metadata": edit::remember("cabinet", &p, name)})
            }
            "component.list" => tree.clone(),
            "joint.list" => json!({"joints": []}),
            "_get_blob" => json!({"shown": {}}),
            _ => json!({}),
        })
    }
}

#[test]
fn taper_fronts_to_builds_each_cabinet_again_with_its_depths() {
    // two 600 wide, picked right to left, 560 deep: tapered to 360 at the right end
    let cabinets = [("B", 600.0, 600.0, 560.0), ("A", 0.0, 600.0, 560.0)];
    let spec = json!({"doors": 1, "shelf_pins": true});
    let mut called = Vec::new();
    let reply = crate::execute(
        "run",
        &json!({"shape": "taper", "value": 360, "selection": []}),
        &mut run_of(&cabinets, &spec, &mut called),
    )
    .unwrap();
    // left to right: A from 560 to 460, B from 460 to 360
    assert_eq!(
        reply["cabinets"],
        json!([
            {"cabinet": "A", "depth": 560.0, "depth_right": 460.0, "bow_r": 0.0, "curve_r": 0.0},
            {"cabinet": "B", "depth": 460.0, "depth_right": 360.0, "bow_r": 0.0, "curve_r": 0.0}
        ])
    );
    // each built again with its right depth as a parameter, and its fronts on the slant
    let added =
        |name: &str| (called.iter()).any(|(c, a)| c == "parameters.add" && a["name"] == name);
    assert!(added("A_depth_right") && added("B_depth_right"));
    assert!(called
        .iter()
        .any(|(c, a)| c == "solid.move" && a["name"] == "B fronts on the slant"));
    // square again: back to A's depth, no taper
    let cabinets = [("A", 0.0, 600.0, 560.0), ("B", 600.0, 600.0, 460.0)];
    let mut called = Vec::new();
    let reply = crate::execute(
        "run",
        &json!({"shape": "square", "selection": []}),
        &mut run_of(&cabinets, &spec, &mut called),
    )
    .unwrap();
    assert_eq!(reply["cabinets"][1]["depth"], json!(560.0));
    assert!(!called.iter().any(|(c, _)| c == "solid.move"));
}

#[test]
fn a_taper_deeper_than_the_run_is_refused() {
    let cabinets = [("A", 0.0, 600.0, 560.0)];
    let spec = json!({});
    let mut called = Vec::new();
    let err = crate::execute(
        "run",
        &json!({"shape": "taper", "value": 600, "selection": []}),
        &mut run_of(&cabinets, &spec, &mut called),
    )
    .unwrap_err();
    assert_eq!(
        err,
        "Taper fronts to must be shallower than the run's first cabinet"
    );
}

#[test]
fn a_bow_is_one_arc_through_both_ends_of_the_run() {
    // two 600 wide, 560 deep, the middle 100 out: radius (600^2 + 100^2) / 200 = 1850
    let b = bow(&[600.0, 600.0], 560.0, 100.0);
    let r = 1850.0;
    assert!((b[0][3] - r).abs() < 1e-9 && (b[1][3] - r).abs() < 1e-9);
    // both frontmost at the run's middle: 660 deep
    assert!((b[0][0] - 660.0).abs() < 1e-9 && (b[1][0] - 660.0).abs() < 1e-9);
    // the centre r behind the middle of the front, from each one's own left
    assert_eq!([b[0][1], b[1][1]], [600.0, 0.0]);
    assert!((b[0][2] - r).abs() < 1e-9);
    // each one's front is 100 behind its frontmost point at the run's ends (d0 deep there)
    let y = |c: [f64; 4], x: f64| c[2] - c[3].signum() * (c[3] * c[3] - (x - c[1]).powi(2)).sqrt();
    assert!((y(b[0], 0.0) - 100.0).abs() < 1e-9);
    assert!((y(b[1], 600.0) - 100.0).abs() < 1e-9);
    // in by 100: the centre out in the room, the ends frontmost, 560 deep
    let b = bow(&[600.0, 600.0], 560.0, -100.0);
    assert!((b[0][3] + r).abs() < 1e-9 && (b[0][0] - 560.0).abs() < 1e-9);
    assert!(y(b[0], 0.0).abs() < 1e-9 && (y(b[0], 600.0) - 100.0).abs() < 1e-9);
}

#[test]
fn bow_fronts_by_builds_each_cabinet_bent() {
    let cabinets = [("A", 0.0, 600.0, 560.0), ("B", 600.0, 600.0, 560.0)];
    let spec = json!({"doors": 1, "shelf_pins": true});
    let mut called = Vec::new();
    let reply = crate::execute(
        "run",
        &json!({"shape": "bow", "value": 100, "selection": []}),
        &mut run_of(&cabinets, &spec, &mut called),
    )
    .unwrap();
    assert_eq!(reply["cabinets"][0]["depth"], json!(660.0));
    assert_eq!(reply["cabinets"][1]["bow_r"], json!(1850.0));
    let added =
        |name: &str| (called.iter()).any(|(c, a)| c == "parameters.add" && a["name"] == name);
    assert!(added("A_bow_r") && added("B_bow_x") && added("B_bow_y"));
    assert!(!added("A_depth_right") && !added("B_depth_right"));
    // the carcass cut to the arc, the doors bent, and no cup holes in them
    let named = |c: &str, n: &str| (called.iter()).any(|(k, a)| k == c && a["name"] == n);
    assert!(named("solid.extrude", "A bow") && named("solid.extrude", "A Door"));
    assert!(called.iter().any(|(c, _)| c == "sketch.arc.center_point"));
    let cups = (called.iter())
        .filter(|(c, a)| c == "solid.cylinder" && a["name"].as_str().unwrap_or("").contains("Door"))
        .count();
    assert_eq!(cups, 0);
    // square again from a bowed run: back to the depth at the run's ends
    let cabinets = [("A", 0.0, 600.0, 660.0)];
    let mut p = Vec::new();
    let reply = crate::execute(
        "run",
        &json!({"shape": "square", "selection": []}),
        &mut run_of(&cabinets, &spec, &mut p),
    )
    .unwrap();
    assert_eq!(reply["cabinets"][0]["depth"], json!(660.0));
}

#[test]
fn a_curved_run_is_one_ring_with_its_ends_on_the_wall() {
    // three 600 wide, 560 deep, the middle 200 out
    let widths = [600.0, 600.0, 600.0];
    let r = ring(&widths, 200.0).unwrap();
    assert!((r * (1.0 - (900.0 / r).cos()) - 200.0).abs() < 1e-6);
    let slices: Vec<([f64; 2], crate::cabinet::Curve)> = (widths.iter())
        .map(|w| {
            (
                [*w, 560.0],
                crate::cabinet::Curve::new(*w, r, 560.0, 19.0, 25.0).unwrap(),
            )
        })
        .collect();
    let placed = on_ring(&slices, r);
    // the middle one square to the wall, the ends turned alike either way
    assert!(placed[1].0.abs() < 1e-12 && (placed[0].0 + placed[2].0).abs() < 1e-12);
    // a corner of a slice where its placing puts it
    let world = |i: usize, right: bool| {
        let (turn, at) = placed[i];
        let c = slices[i].1;
        let p = c.at(c.rb, if right { c.h } else { -c.h });
        let (x, y) = (p[0], p[1] - 280.0);
        let (s, k) = turn.sin_cos();
        [at[0] + k * x - s * y, at[1] + s * x + k * y]
    };
    // the first one's back left corner on the origin, the last one's back right on the wall
    let first = world(0, false);
    assert!(first[0].abs() < 1e-9 && first[1].abs() < 1e-9);
    assert!(world(2, true)[1].abs() < 1e-9 && world(2, true)[0] > 0.0);
    // each one's back right corner is the next one's back left
    for i in 0..2 {
        let (a, b) = (world(i, true), world(i + 1, false));
        assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    }
    // more than a half circle is refused
    assert!(ring(&widths, 1000.0).is_err());
}

#[test]
fn curve_run_by_builds_slices_and_turns_them() {
    let cabinets = [("A", 0.0, 600.0, 560.0), ("B", 600.0, 600.0, 560.0)];
    let spec = json!({"doors": 1, "shelves": 1});
    let mut called = Vec::new();
    let reply = crate::execute(
        "run",
        &json!({"shape": "curve", "curve": 100, "selection": []}),
        &mut run_of(&cabinets, &spec, &mut called),
    )
    .unwrap();
    let r = reply["cabinets"][0]["curve_r"].as_f64().unwrap();
    assert!(r > 1000.0);
    let added =
        |name: &str| (called.iter()).any(|(c, a)| c == "parameters.add" && a["name"] == name);
    // the case a slice: its sides and fronts drawn, no pin rows, the door bent
    let named = |c: &str, n: &str| (called.iter()).any(|(k, a)| k == c && a["name"] == n);
    assert!(named("solid.extrude", "A Side L") && named("solid.extrude", "B Door"));
    assert!(!called.iter().any(|(c, _)| c == "solid.pattern.rectangular"));
    assert!(added("A_curve_r") && added("B_curve_w"));
    // each turned onto the ring, in opposite ways about the run's middle
    let moves: Vec<&Value> = (called.iter())
        .filter(|(c, a)| c == "occurrence.move" && a.get("to_matrix").is_some())
        .map(|(_, a)| &a["to_matrix"])
        .collect();
    // after each rebuild's own move back to where it stood
    assert_eq!(moves.len(), 4);
    let moves = &moves[2..];
    let sin = |m: &Value| m[1][0].as_f64().unwrap();
    assert!(sin(moves[0]) < 0.0 && (sin(moves[0]) + sin(moves[1])).abs() < 1e-9);
}
