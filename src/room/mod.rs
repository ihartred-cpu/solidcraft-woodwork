//! A room file: the cabinets of one room as another program (an estimate, a takeoff) lists them,
//! read into Cabinet runs. `docs/dev/room.md` has the format.

use crate::kit::check;
use serde_json::{json, Map, Value};

/// The folder grant in `plugin.json` that a room file is read from.
pub const FOLDER: &str = "rooms";
pub const FORMAT: &str = "cabinet-room";

/// The Cabinet fields a room file may set, on the file's `defaults`, a run or a cabinet (the
/// nearest wins). A key that is none of these is refused, so a misspelt one is not lost.
const FIELDS: [&str; 24] = [
    "height",
    "depth",
    "thickness",
    "back_thickness",
    "material",
    "doors",
    "door_hinge",
    "drawers",
    "drawer_height",
    "drawers_at",
    "dividers",
    "shelves",
    "shelf_pins",
    "reveal",
    "fronts",
    "front_style",
    "handles",
    "door_handles",
    "wall_mount",
    "top",
    "back",
    "plinth_type",
    "plinth_setback",
    "toe_kick",
];

/// One cabinet to build: the Cabinet entry's `params`, and where it stands when it starts a run
/// or follows a gap. The others stand right of the one before.
#[derive(Debug)]
pub struct Cabinet {
    pub params: Value,
    pub start: Option<Start>,
}

/// The middle of the cabinet's footprint and its underside, in mm in the world, and its turn in
/// degrees.
#[derive(Debug, PartialEq)]
pub struct Start {
    pub at: [f64; 3],
    pub turn: i32,
}

/// The file's name from the `file` field: a name in the approved folder, `.json` added.
pub fn file_name(params: &Value) -> Result<String, String> {
    let name = params["file"].as_str().unwrap_or("").trim();
    check(
        !name.is_empty(),
        "type the room file's name, such as pantry",
    )?;
    let plain = |c: char| c.is_alphanumeric() || " -_.".contains(c);
    check(
        name.chars().all(plain) && !name.starts_with('.'),
        "file: a file name of letters, digits, spaces, - _ and . only, such as pantry",
    )?;
    Ok(match name.to_lowercase().ends_with(".json") {
        true => name.into(),
        false => format!("{name}.json"),
    })
}

fn known(of: &str, all: &Value, own: &[&str]) -> Result<Map<String, Value>, String> {
    let all = (all.as_object()).ok_or(format!("{of} must be a set of fields"))?;
    let mut fields = Map::new();
    for (key, value) in all {
        if FIELDS.contains(&key.as_str()) {
            fields.insert(key.clone(), value.clone());
        } else {
            check(
                own.contains(&key.as_str()),
                &format!("{of}: unknown field `{key}`"),
            )?;
        }
    }
    Ok(fields)
}

fn number(of: &str, from: &Value, key: &str, default: Option<f64>) -> Result<f64, String> {
    match (&from[key], default) {
        (Value::Null, Some(default)) => Ok(default),
        (v, _) => (v.as_f64()).ok_or(format!("{of}: {key} must be a number")),
    }
}

/// The cabinets in `file`, in the order they are built. Each wall has the point at its left end
/// as you face it and the turn of its cabinets (0: they face -Y, along +X); each run starts
/// `start` along its wall, `bottom` above the floor.
pub fn cabinets(file: &Value) -> Result<Vec<Cabinet>, String> {
    check(
        file["format"] == FORMAT && file["version"] == 1,
        &format!("not a room file: it must have \"format\": \"{FORMAT}\" and \"version\": 1"),
    )?;
    let units = file["units"].as_str().unwrap_or("");
    let mm = match units {
        "in" => 25.4,
        "mm" => 1.0,
        _ => return Err("the room file's units must be in or mm".into()),
    };
    let shared = match &file["defaults"] {
        Value::Null => Map::new(),
        defaults => known("defaults", defaults, &[])?,
    };
    let walls: Vec<&Value> = file["walls"].as_array().into_iter().flatten().collect();
    let mut out: Vec<Cabinet> = Vec::new();
    for (i, run) in (file["runs"].as_array().into_iter().flatten()).enumerate() {
        let of = format!("run {}", i + 1);
        let run_fields = known(&of, run, &["wall", "start", "bottom", "cabinets"])?;
        let wall = walls
            .iter()
            .find(|w| w["name"].is_string() && w["name"] == run["wall"])
            .ok_or(format!(
                "{of}: no wall `{}`",
                run["wall"].as_str().unwrap_or("")
            ))?;
        let wall_name = format!("wall {}", wall["name"].as_str().unwrap_or(""));
        let turn = number(&wall_name, wall, "angle", Some(0.0))?;
        check(
            turn % 90.0 == 0.0,
            &format!("{wall_name}: angle must be a quarter turn (0, 90, 180 or -90)"),
        )?;
        let (x, y) = match (wall["at"][0].as_f64(), wall["at"][1].as_f64()) {
            (Some(x), Some(y)) => (x, y),
            _ => return Err(format!("{wall_name}: at must be two numbers")),
        };
        let bottom = number(&of, run, "bottom", Some(0.0))?;
        let mut along = number(&of, run, "start", Some(0.0))?;
        let mut first = true;
        for item in run["cabinets"].as_array().into_iter().flatten() {
            if !item["gap"].is_null() {
                known(&of, item, &["gap"])?;
                let gap = number(&of, item, "gap", None)?;
                check(gap > 0.0, &format!("{of}: a gap must be more than 0"))?;
                along += gap;
                first = true;
                continue;
            }
            let name = item["name"].as_str().unwrap_or("").trim();
            check(!name.is_empty(), &format!("{of}: a cabinet has no name"))?;
            let taken = |c: &Cabinet| {
                let other = c.params["name"].as_str().unwrap_or("");
                crate::kit::prefix(other) == crate::kit::prefix(name)
            };
            check(
                !out.iter().any(taken),
                &format!("two cabinets named {name}: give each its own name"),
            )?;
            let mut p = shared.clone();
            p.extend(run_fields.clone());
            p.extend(known(name, item, &["name", "width"])?);
            let mut p = Value::Object(p);
            let width = number(name, item, "width", None)?;
            let depth = number(name, &p, "depth", None)?;
            let height = number(name, &p, "height", None)?;
            check(
                width > 0.0 && depth > 0.0 && height > 0.0,
                &format!("{name}: width, depth and height must be more than 0"),
            )?;
            let kick = number(name, &p, "toe_kick", Some(0.0))?;
            if let Some(all) = p.as_object_mut() {
                all.remove("toe_kick");
            }
            p["name"] = json!(name);
            p["units"] = json!(units);
            p["width"] = json!(width);
            p["plinth"] = json!(kick);
            if p["thickness"].is_null() {
                // Cabinet's own default, in the file's units
                p["thickness"] = json!(if units == "in" { 0.75 } else { 18.0 });
            }
            let start = first.then(|| {
                // along the wall, and out of it: the cabinet's own +X and -Y, turned
                let (sin, cos) = match (turn as i64).rem_euclid(360) {
                    90 => (1.0, 0.0),
                    180 => (0.0, -1.0),
                    270 => (-1.0, 0.0),
                    _ => (0.0, 1.0),
                };
                let (u, v) = (along + width / 2.0, -depth / 2.0);
                Start {
                    at: [x + u * cos - v * sin, y + u * sin + v * cos, bottom].map(|s| s * mm),
                    turn: turn as i32,
                }
            });
            out.push(Cabinet { params: p, start });
            along += width;
            first = false;
        }
    }
    check(!out.is_empty(), "the room file has no cabinets")?;
    Ok(out)
}

#[cfg(test)]
mod tests;
