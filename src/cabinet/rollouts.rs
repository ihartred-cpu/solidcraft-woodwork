//! Rollouts: trays on concealed runners behind the doors, each a box in a component of its own
//! on a slider joint, stacked from the floor of the door opening, the shelves over them.

use super::doors::hinged_left;
use super::input::{Input, ROLLOUT_SETBACK};
use super::Cabinet;
use crate::fittings;
use crate::hardware;
use crate::kit::mm;

/// The blocking strip on a hinge side, in mm: its thickness (the runner's offset from the side,
/// so the tray clears the hinges and their plates) and its height.
pub const BLOCK: [f64; 2] = [25.0, 50.0];

/// The rollouts (`Input::rollouts`): each a box on a pair of concealed runners (Blum's rule:
/// the box 42 mm narrower inside than the opening, as long as the runner), `ROLLOUT_SETBACK`
/// behind the front of the opening, the lowest one's runners on the floor of the door opening
/// and the rest a pitch apart (`Cabinet::rollout_gap`). On a side a door hinges on, a blocking
/// strip (`BLOCK`) narrows the opening; the runner is screwed through it into the side. The
/// boxes are made (bottom in a groove, the back notched over the runners with their hooks'
/// holes) or bought, as the drawers' (`drawer_box`).
/// ponytail: the blocking is not checked against the hinge plates' screw holes, which a
/// tray at a hinge's height has behind it: move the hinge or the tray.
pub fn build(cabinet: &Cabinet) {
    let Cabinet {
        kit,
        ew,
        et,
        ein,
        erh,
        ..
    } = cabinet;
    let Some(erh) = erh else { return };
    let Input {
        d,
        t,
        plinth,
        doors,
        hinge_right,
        inset,
        rollouts,
        rollout_kind: kind,
        rollout_slide: (length, label),
        bought,
        box_t,
        ..
    } = cabinet.input;
    let Some((_, pitch)) = cabinet.rollout_gap() else {
        return;
    };
    let (ebase, _) = cabinet.shelf_zone();
    // the drawers' box boards: their parameters, which the drawers have made already
    let [bt, bb] = [
        ("drawer_thickness", box_t[0], "drawer box board thickness"),
        ("drawer_bottom", box_t[1], "drawer box bottom thickness"),
    ]
    .map(|(key, value, comment)| match cabinet.input.drawers > 0.0 {
        true => format!("{}_{key}", kit.prefix),
        false => kit.parameter(key, value, comment),
    });
    let named = (hardware::SLIDE_TYPES.iter())
        .find(|k| k.0 == kind)
        .map_or("", |k| k.1);
    let travel = hardware::travel(kind, length);
    // The sides the doors hinge on: the first door's left, the last door's right.
    let count = doors as usize;
    let first = usize::from(hinge_right && count != 2);
    let block_l = count > 0 && hinged_left(0, count, first, inset);
    let block_r = count > 0 && !hinged_left(count - 1, count, first, inset);
    let [block_t, block_h] = BLOCK.map(mm);
    let [foot, up] = hardware::runner_foot(kind);
    let (foot, up) = (mm(foot), mm(up));
    let y0 = format!("{ein} + {}", mm(ROLLOUT_SETBACK));
    let len = mm(length);
    let back_y = format!("{y0} + {len} - {bt}");
    let holes = hardware::runner_holes(kind, length);
    for k in 0..rollouts as usize {
        let tray = format!("Rollout {}", k + 1);
        // the runners' feet, on the floor or a pitch over the tray below
        let fz = format!("{ebase} + {pitch}*{k}");
        let z = format!("{fz} + {foot}");
        // the opening between the sides, or a blocking strip on a hinge side
        let x_l = match block_l {
            true => format!("{et} + {block_t}"),
            false => et.clone(),
        };
        let x_r = match block_r {
            true => format!("{ew} - {et} - {block_t}"),
            false => format!("{ew} - {et}"),
        };
        for (on, side, bx) in [
            (block_l, "L", et.clone()),
            (block_r, "R", format!("{ew} - {et} - {block_t}")),
        ] {
            if on {
                let part = format!("{tray} Blocking {side}");
                kit.panel(&part, [&bx, &y0, &fz], [&block_t, &len, &block_h], None);
            }
        }
        // Blum's rule: the box's inside 42 mm narrower than the opening
        let x = format!("{x_l} + 21 mm - {bt}");
        let box_w = format!("(({x_r}) - ({x_l}) - 42 mm + 2*{bt})");
        let right = format!("{x} + {box_w} - {bt}");
        let inner_x = format!("{x} + {bt}");
        let inner_w = format!("{box_w} - 2*{bt}");
        let (inner_y, inner_d) = (format!("{y0} + {bt}"), format!("{len} - 2*{bt}"));
        kit.open(&tray);
        let panel = |part: &str, corner: [&str; 3], size: [&str; 3]| {
            kit.panel(&format!("{tray} {part}"), corner, size, None)
        };
        panel("Left", [&x, &y0, &z], [&bt, &len, erh]);
        panel("Right", [&right, &y0, &z], [&bt, &len, erh]);
        panel("Box front", [&inner_x, &y0, &z], [&inner_w, &bt, erh]);
        panel("Box back", [&inner_x, &back_y, &z], [&inner_w, &bt, erh]);
        // The bottom over the runners (`UNDER_RECESS`): plain between the boards on a bought
        // box, which its maker has machined; on a made one in a groove round the four boards,
        // the back notched over the runners with their rear hooks' holes.
        let bz = format!("{z} + {}", mm(hardware::UNDER_RECESS));
        match bought {
            true => panel(
                "Bottom",
                [&inner_x, &inner_y, &bz],
                [&inner_w, &inner_d, &bb],
            ),
            false => {
                let g = mm(super::drawers::BOTTOM_GROOVE);
                let (gx, gy) = (format!("{inner_x} - {g}"), format!("{inner_y} - {g}"));
                let (gw, gd) = (format!("{inner_w} + 2*{g}"), format!("{inner_d} + 2*{g}"));
                let targets: Vec<String> = (["Left", "Right", "Box front", "Box back"].iter())
                    .map(|b| format!("{} {tray} {b}", kit.name))
                    .collect();
                let groove = format!("{tray} Bottom groove");
                kit.panel(&groove, [&gx, &gy, &bz], [&gw, &gd, &bb], Some(&targets));
                panel("Bottom", [&gx, &gy, &bz], [&gw, &gd, &bb]);
                let back = format!("{tray} Box back");
                let target = [format!("{} {back}", kit.name)];
                let ends = [
                    (x.clone(), format!("{x} + 17.5 mm"), "Left"),
                    (
                        format!("{x} + {box_w} - 35 mm"),
                        format!("{x} + {box_w} - 17.5 mm"),
                        "Right",
                    ),
                ];
                for (n, (notch_x, hook_x, side)) in ends.iter().enumerate() {
                    kit.panel(
                        &format!("{back} notch {}", n + 1),
                        [notch_x, &format!("{back_y} - 1 mm"), &format!("{z} - 1 mm")],
                        [
                            "35 mm",
                            &format!("{bt} + 2 mm"),
                            &format!("{} + 1 mm", mm(hardware::UNDER_RECESS)),
                        ],
                        Some(&target),
                    );
                    let at = kit.at(hook_x, &format!("{back_y} + {bt}"), &format!("{bz} + 7 mm"));
                    let what = format!("{side} hook");
                    fittings::hole(kit, &back, at, [0, -1, 0], "6 mm", "10 mm", &what);
                }
            }
        }
        // a runner model under each side
        let model = format!("{} {label}", hardware::SLIDE_UNDER);
        let component = format!("{} {tray}", kit.name);
        let half = mm(hardware::UNDER_SIZE[0] / 2.0);
        for runner_x in [format!("{inner_x} + {half}"), format!("{right} - {half}")] {
            let at = kit.at(&runner_x, &y0, &z);
            hardware::copy(
                kit,
                &model,
                &component,
                at,
                hardware::upright([0, -1, 0]),
                None,
            );
        }
        // straight out of the opening, as far as the runner travels
        let at = [0.0, -d / 2.0 + if inset { t } else { 0.0 }, plinth + t];
        kit.close(&tray, None, "slider", "slide", at, [0, -1, 0], travel);
        // The runners' cabinet profiles: their system screws' holes in each carcass side, from
        // the runner's front end (`hardware::runner_holes`), through a blocking strip first.
        // The left side's first hole is named with the runner as the drawers' are, which the
        // cut list counts; a bought box's right side's first one says so (`cutlist::bought`).
        let hz = format!("{fz} + {up}");
        let sides = [
            ("Side L", et.clone(), -1, "Left", block_l),
            ("Side R", format!("{ew} - {et}"), 1, "Right", block_r),
        ];
        for (side, inner, out, hand, blocked) in &sides {
            for (n, along) in holes.iter().enumerate() {
                let y = format!("{y0} + {}", mm(*along));
                let what = match (n, *hand) {
                    (0, "Left") => format!("{tray} Left slide 1 ({label}, {named})"),
                    (0, _) if bought => {
                        format!(
                            "{tray} Right slide 1 ({label}, {named}, {})",
                            hardware::BOUGHT
                        )
                    }
                    _ => format!("{tray} slide {}", n + 1),
                };
                let depth = hardware::screw_depth(et);
                let position = kit.at(inner, &y, &hz);
                fittings::hole(
                    kit,
                    side,
                    position,
                    [*out, 0, 0],
                    "HW_screw_d",
                    &depth,
                    &what,
                );
                if *blocked {
                    let face = match *out {
                        -1 => format!("{inner} + {block_t}"),
                        _ => format!("{inner} - {block_t}"),
                    };
                    let block = format!("{tray} Blocking {}", &side[5..]);
                    let position = kit.at(&face, &y, &hz);
                    let what = format!("slide {}", n + 1);
                    fittings::hole(
                        kit,
                        &block,
                        position,
                        [*out, 0, 0],
                        "HW_screw_d",
                        &block_t,
                        &what,
                    );
                }
            }
        }
    }
}
