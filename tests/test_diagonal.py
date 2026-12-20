"""The diagonal corner cabinet: one front and one door at 45 degrees."""
from helpers import *


def cli(script, *extra):
    """These tests count the doors' and pins' holes: cabinets without joinery
    (tests/test_joints.py has it)."""
    approval = next(s["params"]["approval"] for s in flat(script) if s["command"] == "plugin.run")
    return designed(approval, NONE, script, *extra)

CORNER = {"name": "C", "width": 1000, "return": 900, "plinth": 100, "doors": "hinged right"}


def test_diagonal_door_resize_and_mirror(approval):
    # Diagonal corner cabinet, in an inch design: boards cut at 45 degrees, one door and the
    # plinth standing at 45 degrees. Then wider, and the mirror image.
    corner = CORNER
    diagonal = {**corner, "shape": "diagonal", "handles": "knob", "shelf_pins": True}
    measure = {"command": "inspect.measure", "params": {}}
    results = cli([{"command": "document.units", "params": {"units": "in"}},
                   plugin(approval, "corner", diagonal), measure,
                   plugin(approval, "cutlist"),
                   drive("C Door hinge", 90), measure,
                   {"command": "parameters.change", "params": {"changes": {"C_width": "1100 mm"}}}, measure,
                   {"command": "document.inspect", "params": {"bodies": False, "timeline": True}}],
                  "--save", str(ROOT / "dist" / "diagonal.sc"))
    box = boxes(results[2])
    assert len(box) == 9, sorted(box)  # 2 sides, 2 backs, bottom, top, shelf, plinth, door
    assert box["C Side L"] == [-500, -450, 0, 200.075, -430.95, 876.3], box["C Side L"]  # 660 deep at the return's end
    # 964 x 864 less a corner of 304 x 304, cut across
    for part in ("C Bottom", "C Top", "C Shelf 1"):
        assert volume(results[2], part) == 15140663, (part, volume(results[2], part))
    # from the return's end to the back leg's end, 2 mm in front of the carcass
    door = [round(v, 1) for v in box["C Door"]]
    assert door == [220.3, -447.8, 103.2, 497.8, -170.3, 873.1], door  # inside the footprint: x <= 500, y >= -450
    csv = results[3]["result"]["csv"]
    assert '1,30 5/16,14 11/16,3/4,"Birch plywood",yes,L2 W2,"C Door"' in csv, csv
    assert '1,16 11/16,3 15/16,3/4,"Birch plywood",yes,,"C Plinth"' in csv, csv
    hardware = {h["item"]: h["qty"] for h in results[3]["result"]["hardware"]}
    assert hardware == {"Hinge, cup": 2, "Shelf pin, 5 mm": 8, "Knob": 1}, hardware
    door = [round(v, 1) for v in boxes(results[5])["C Door"]]
    assert door == [484.3, -461.2, 103.2, 761.8, -183.8, 873.1], door  # swung out square to the front
    assert volume(results[7], "C Bottom") == 16782582, volume(results[7], "C Bottom")
    assert boxes(results[7])["C Side L"][3] == 250.075, boxes(results[7])["C Side L"]  # 760 deep now
    assert not [f["name"] for f in results[8]["timeline"] if f["warning"]]
    results = cli([plugin(approval, "corner", {**diagonal, "corner": "right", "doors": "hinged right"}), measure,
                   drive("C Door hinge", 90), measure])
    mirror = boxes(results[1])
    for part in ("C Door", "C Bottom", "C Plinth", "C Side R"):
        x0, y0, z0, x1, y1, z1 = box[part.replace("Side R", "Side L")]
        assert [round(v, 3) for v in mirror[part]] == [-x1, y0, z0, -x0, y1, z1], (part, mirror[part])
    door = [round(v, 1) for v in boxes(results[3])["C Door"]]
    assert door == [-511.2, -711.8, 103.2, -233.8, -434.3, 873.1], door  # hinged at the return's end


def test_inset_diagonal_door(approval):
    # Inset, in an inch design: the door's face on the front's line, between the two ends (which
    # stand at 45 degrees to it, so its edges keep the reveal from their inner corners, 12.7 mm
    # along it), from 120 to 700 between bottom and top. The shelf's cut edge a panel back.
    diagonal = {**CORNER, "shape": "diagonal", "fronts": "inset", "handles": "knob"}
    results = cli([{"command": "document.units", "params": {"units": "in"}},
                   plugin(approval, "corner", diagonal), MEASURE,
                   drive("C Door hinge", 90), MEASURE,
                   {"command": "document.inspect", "params": {"bodies": False, "timeline": True}}],
                  "--save", str(ROOT / "dist" / "diagonal-inset.sc"))
    door = [round(v, 1) for v in boxes(results[2])["C Door"]]
    assert door == [198.4, -438.2, 122.2, 488.2, -148.4, 854.1], door
    assert cylinders(results[2], "C Door") == 3, cylinders(results[2], "C Door")  # 2 cups, a knob
    assert volume(results[2], "C Bottom") == 15140663, volume(results[2], "C Bottom")
    # (the shop's 961.9 x 861.9 shelf less its cut corner)
    assert abs(volume(results[2], "C Shelf 1") - 14999375) < 2, volume(results[2], "C Shelf 1")
    # swung square to the front about its front edge, the back edge clear of the end panel
    door = [round(v, 1) for v in boxes(results[4])["C Door"]]
    assert door == [474.8, -451.7, 122.2, 764.6, -161.8, 854.1], door
    assert not [f["name"] for f in results[5]["timeline"] if f["warning"]]
