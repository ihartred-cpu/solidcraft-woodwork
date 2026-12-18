//! A face frame (`face_frame` yes): solid wood on the carcass's front edges, a panel thick, the
//! overlay fronts a panel further forward (`cabinet::build`'s `efront`). Two stiles the full
//! height, flush with the sides' outer faces; a top rail flush with the top; a bottom rail whose
//! top is flush with the bottom board's (never below the floor); a rail behind each gap between
//! two drawers and behind the gap between drawers and doors; a mullion behind each gap between
//! doors. Glued and pocket-screwed: two screws in each end of a rail or mullion, counted with
//! the cabinet's fasteners. The parts are timber, bought by length (`material::HARDWOOD`).
//!
//! ponytail: the hinge plates' and slides' screw holes stay in the sides: a face frame cabinet
//! needs face frame hinge plates and rear slide brackets or spacers, which the cut list does not
//! name. The frame is as thick as the panels.

use super::Cabinet;

/// Each body's part name starts with this: `fittings::is_face_frame`.
const PART: &str = "Face frame";

pub(super) fn build(cabinet: &Cabinet) {
    let Some(fw) = &cabinet.eff else { return };
    let Cabinet {
        kit,
        ew,
        eh,
        et,
        epl,
        er,
        ein,
        edraw,
        erail,
        ..
    } = cabinet;
    let input = &cabinet.input;
    let y = format!("-{et}");
    // the bottom rail's top flush with the bottom board's, the frame never below the floor
    let z0 = format!("max(0 mm, {epl} + {et} - {fw})");
    let inner = format!("({ew} - 2*{fw})");
    let panel = |part: &str, x: &str, z: &str, w: &str, h: &str| {
        kit.panel(&format!("{PART} {part}"), [x, &y, z], [w, et, h], None);
    };
    let tall = format!("{eh} - {z0}");
    panel("stile L", "0 mm", &z0, fw, &tall);
    panel("stile R", &format!("{ew} - {fw}"), &z0, fw, &tall);
    panel("top rail", fw, &format!("{eh} - {fw}"), &inner, fw);
    panel("bottom rail", fw, &z0, &inner, fw);
    // the middle of each gap between two fronts one over the other: between the drawers,
    // bottom up, and between the drawers and the doors (the carcass's own rail's middle)
    let mut gaps = Vec::new();
    let mut z = edraw.clone();
    let fronts = super::drawers::stack(cabinet);
    for (front, _, _) in fronts.iter().take(fronts.len().saturating_sub(1)) {
        z = format!("{z} + {front} + {er}");
        gaps.push(format!("{z} - {er}/2"));
    }
    if let Some(rail) = erail {
        gaps.push(format!("{rail} + {et}/2"));
    }
    for (i, gap) in gaps.iter().enumerate() {
        let z = format!("{gap} - {fw}/2");
        panel(&format!("rail {}", i + 1), fw, &z, &inner, fw);
    }
    // a mullion behind each gap between doors, from rail to rail
    let doors = input.doors as usize;
    let (low, high) = match erail {
        Some(rail) if input.drawers_top => {
            (format!("{z0} + {fw}"), format!("{rail} + {et}/2 - {fw}/2"))
        }
        Some(rail) => (format!("{rail} + {et}/2 + {fw}/2"), format!("{eh} - {fw}")),
        None => (format!("{z0} + {fw}"), format!("{eh} - {fw}")),
    };
    let door_w = format!(
        "(({ew} - 2*{ein} - 2*{er} - {}*{er}) / {})",
        doors.max(1) - 1,
        doors.max(1)
    );
    for i in 1..doors {
        let x = format!("{ein} + {er} + ({door_w} + {er})*{i} - {er}/2 - {fw}/2");
        panel(
            &format!("mullion {i}"),
            &x,
            &low,
            fw,
            &format!("{high} - ({low})"),
        );
    }
    // two pocket screws in each end of every rail and mullion
    let joined = 2 + gaps.len() + doors.saturating_sub(1);
    cabinet
        .joinery
        .count("pocket_screws", (4 * joined).to_string());
}
