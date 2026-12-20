"""Joinery chosen when a cabinet is built (`src/joint/`): holes, rows that follow a resize, Edit."""
from helpers import *


def holes(faces, radius):
    """The centres of the round faces of this radius in `model.faces`' reply, rounded, sorted."""
    found = [f["centroid"] for f in faces["faces"] if abs((f.get("cylinder") or {}).get("radius", 0) - radius) < 0.01]
    return sorted([round(c[0], 1), round(c[1], 1), round(c[2], 1)] for c in found)


def hardware(result):
    return {h["item"]: h["qty"] for h in result["result"]["hardware"]}


def test_dowels_and_confirmat_follow_a_resize_and_edit(approval):
    # D: the shop's 600 x 876.3 x 600.075 with dowels (set: the shop's default is confirmat): 500.075 mm between the first
    # and last, at most 250 apart: 4 a joint, 166.69 apart. C beside it with confirmat screws,
    # the shop's row: 37 from the front, every 96, 6 a joint. (Settings before D Side R is
    # picked, so they do not rebuild D.)
    results = designed(approval, {"joints": "dowels"}, [plugin(approval, "cabinet", {"name": "D", "shelves": 0, "place": "origin"}),
                   setting(approval, {"joints": "confirmat"}), select("D Side R"),
                   plugin(approval, "cabinet", {"name": "C", "shelves": 0, "place": "right"}),
                   MEASURE, faces("D Bottom"), faces("C Side R"), plugin(approval, "cutlist"),
                   {"command": "parameters.change", "params": {"name": "D_depth", "expression": "900 mm"}},
                   MEASURE, plugin(approval, "cutlist"),
                   select("D Top"),
                   # joinery is design-wide: set in Woodwork settings, then applied to D alone
                   setting(approval, {"joints": "none"}), plugin(approval, "rebuild", {"with": "settings", "selection": ["D Top"]}),
                   setting(approval, {"joints": "confirmat"}), MEASURE, plugin(approval, "cutlist"),
                   {"command": "document.inspect", "params": {"bodies": False, "timeline": True}}],
                  "--save", str(ROOT / "dist" / "joints.sc"))
    measure = results[3]
    for part in ("Side L", "Side R", "Bottom", "Top"):
        assert cylinders(measure, f"D {part}") == 8, (part, cylinders(measure, f"D {part}"))
        assert cylinders(measure, f"C {part}") == 12, (part, cylinders(measure, f"C {part}"))
    # the dowels in the bottom's ends: 8 mm, half way through its thickness, 24 mm deep
    dowels = holes(results[4], 4)
    assert len(dowels) == 8, dowels
    ys = sorted({d[1] for d in dowels})
    near = lambda got, want: len(got) == len(want) and all(abs(a - b) < 0.15 for a, b in zip(got, want))
    assert near(ys, [-250.04, -83.35, 83.35, 250.04]), ys  # 50 mm in from each edge
    assert {d[2] for d in dowels} == {9.5}, dowels
    assert near(sorted({d[0] for d in dowels}), [-269.5, 269.5]), dowels  # in from x = -280.95
    # confirmat: 7 mm through C's right side (the shop's 8 mm bit is layflat's bore map), at
    # the bottom's and top's middles
    clear = holes(results[5], 3.5)
    assert len(clear) == 12 and {c[2] for c in clear} == {9.5, 866.8}, clear
    assert hardware(results[6]) == {"Dowel, 8 x 35 mm": 16, "Confirmat screw, 7 x 50 mm": 24}, hardware(results[6])
    # 900 deep: 5 a joint
    assert cylinders(results[8], "D Side L") == 10 and cylinders(results[8], "D Top") == 10
    assert hardware(results[9])["Dowel, 8 x 35 mm"] == 20, hardware(results[9])
    # Edit to none: no holes, no dowels to buy; C keeps its screws
    assert cylinders(results[12], "D Side L") == 0 and cylinders(results[12], "C Side L") == 12
    assert hardware(results[13]) == {"Confirmat screw, 7 x 50 mm": 24}, hardware(results[13])
    assert not [f["name"] for f in results[14]["timeline"] if f["warning"] or f["error"]]


def test_rails_and_joinery_by_edit(approval):
    # Rails instead of a top: one dowel in the middle of each rail. A cabinet made without joinery gets it
    # by Edit, and keeps it through the next Edit (its shelf unjoined: none inside).
    results = designed(approval, {}, [plugin(approval, "cabinet", {"name": "S", "top": "rails", "doors": 2, "shelves": 0, "place": "origin"}),
                   setting(approval, NONE), plugin(approval, "cabinet", {"name": "O", "shelves": 0, "place": "origin"}),
                   select("O Top"), plugin(approval, "edit", {"joints": "dowels"}),
                   select("O Top"), plugin(approval, "edit", {"shelves": 1}), MEASURE, plugin(approval, "cutlist")])
    measure = results[6]
    assert cylinders(measure, "S Rail front") == 2 and cylinders(measure, "S Rail back") == 2
    assert cylinders(measure, "S Bottom") == 8
    assert cylinders(measure, "O Bottom") == 8 and cylinders(measure, "O Side L") == 8
    assert hardware(results[7]) == {"Hinge, cup": 4, "Dowel, 8 x 35 mm": 8 + 4 + 16}, hardware(results[7])


def test_dividers_and_the_rail(approval):
    # W: 1200 wide, two dividers doweled into the bottom and the top (the inside's method), the
    # sides with confirmat. M: a drawer over a door, the rail screwed to the sides.
    results = designed(approval, {"joints": "confirmat", "joints_inner": "dowels"},
                       [plugin(approval, "cabinet", {"name": "W", "width": 1200, "dividers": 2, "shelves": 0, "place": "origin"}),
                        setting(approval, {"joints": "none", "joints_inner": "confirmat"}),
                        plugin(approval, "cabinet", {"name": "M", "doors": 1, "drawers": 1, "shelves": 0, "place": "origin"}),
                   MEASURE, faces("W Divider 1"), plugin(approval, "cutlist")])
    measure = results[2]
    # dividers 574.675 deep (back groove): 474.675 between the first and last dowels, 3 a joint;
    # 2 ends a divider. The sides' confirmat follow the shop's row: 6 a joint
    assert cylinders(measure, "W Divider 1") == 6, cylinders(measure, "W Divider 1")
    assert (cylinders(measure, "W Bottom"), cylinders(measure, "W Top")) == (12 + 6, 12 + 6)
    ends = holes(results[3], 4)
    assert len(ends) == 6 and {e[2] for e in ends} == {30.5, 845.8}, ends
    assert cylinders(measure, "M Rail") == 4 and cylinders(measure, "M Bottom") == 0, (cylinders(measure, "M Rail"), cylinders(measure, "M Bottom"))
    assert hardware(results[4]) == {"Hinge, cup": 2, "Drawer slide, full extension, 550 mm, pair": 1, "Dowel, 8 x 35 mm": 12,
                                    "Confirmat screw, 7 x 50 mm": 28}, hardware(results[4])


def test_corner_cabinets(approval):
    # C: a left L, 900 x 900, at the shop's sizes, with the shop's default confirmat (the
    # counts measured).
    results = designed(approval, {}, [plugin(approval, "corner", {"name": "C", "shelves": 0, "place": "origin"}),
                   plugin(approval, "corner", {"name": "S", "shelves": 0, "boards": "split", "place": "origin"}),
                   setting(approval, {"joints": "confirmat"}),
                   plugin(approval, "corner", {"name": "D", "shelves": 1, "shape": "diagonal", "corner": "right",
                                               "wall_mount": "rail", "place": "origin"}),
                   MEASURE, plugin(approval, "cutlist"),
                   {"command": "document.inspect", "params": {"bodies": False, "timeline": True}},
                   select("C Top"), plugin(approval, "edit", {"joints": "none"}), MEASURE])
    measure = results[3]
    counts = {part: cylinders(measure, f"C {part}") for part in ("Side R", "Back", "Back return", "Side L", "Bottom", "Top")}
    assert counts == {"Side R": 21, "Back": 36, "Back return": 36, "Side L": 21, "Bottom": 30, "Top": 30}, counts
    # split: the return's piece takes the return's end and the front of the back return, and
    # keeps its own two dowels into the back leg's board
    assert cylinders(measure, "S Bottom return") == 11, cylinders(measure, "S Bottom return")
    # a right diagonal on a hanging rail: the backs stand on the bottom, screwed up into
    assert cylinders(measure, "D Back") > 0 and cylinders(measure, "D Bottom") > 0
    hardware_ = hardware(results[4])
    assert "Dowel, 8 x 35 mm" not in hardware_ and hardware_["Confirmat screw, 7 x 50 mm"] > 0, hardware_
    assert not [f["name"] for f in results[5]["timeline"] if f["warning"] or f["error"]]
    assert cylinders(results[8], "C Back") == 0


def test_screws(approval):
    # 4.5 mm through the side, a 3 mm pilot into the end: 4 a joint at the shop's 600.075 deep
    results = designed(approval, {"joints": "screws"}, [plugin(approval, "cabinet", {"name": "P", "shelves": 0, "place": "origin"}),
                   MEASURE, faces("P Side L"), faces("P Bottom"), plugin(approval, "cutlist")])
    assert cylinders(results[1], "P Side L") == 8 and cylinders(results[1], "P Top") == 8
    clear = holes(results[2], 2.25)
    assert len(clear) == 8 and {c[0] for c in clear} == {-290.5}, clear
    assert len(holes(results[3], 1.5)) == 8
    assert hardware(results[4]) == {"Screw, 4 x 50 mm": 16}, hardware(results[4])


def test_dado(approval):
    # The bottom and top 6 mm longer at each end, in grooves in the sides; a divider into the
    # bottom and top. The cut list gives the longer boards and no hardware.
    results = designed(approval, {"joints": "dado", "joints_inner": "dado"},
                       [plugin(approval, "cabinet", {"name": "G", "shelves": 0, "dividers": 1, "place": "origin"}),
                   MEASURE, plugin(approval, "cutlist")])
    box = boxes(results[1])
    assert box["G Bottom"][0] == -286.95 and box["G Bottom"][3] == 286.95, box["G Bottom"]
    assert box["G Divider 1"][2] == 13.05 and box["G Divider 1"][5] == 863.25, box["G Divider 1"]
    # the side lost the two grooves, 6 x 18 x 560 each, and the back's 9 x 6 through its 720
    # (#419), less where the grooves already took 6 of its 9 mm
    side = volume(results[1], "G Side L")
    assert abs(side - 9810966) < 100, side  # measured on the shop's 876.3 x 600.075 x 19.05 side
    assert cylinders(results[1], "G Side L") == 0
    assert "573.9" in results[2]["result"]["csv"], results[2]["result"]["csv"][:400]
    assert hardware(results[2]) == {}, hardware(results[2])


def test_finger_joints(approval):
    # Finger joints on the shell (#131): the bottom and top run through the sides to the outside,
    # 31 fingers 560/31 mm wide along each corner (the fingers as wide as the 18 mm boards), the
    # sides keeping the outer ones: a side loses 15 at each of its two corners, a bottom or top
    # 16 at each end. The cut list notes them; no hardware.
    results = designed(approval, {"joints": "finger"},
                       [plugin(approval, "cabinet", {"name": "F", "shelves": 0, "place": "origin"}),
                        MEASURE, plugin(approval, "cutlist")])
    box = boxes(results[1])
    assert box["F Bottom"][0] == -300 and box["F Bottom"][3] == 300, box["F Bottom"]
    w = 560 / 31
    side, bottom = volume(results[1], "F Side L"), volume(results[1], "F Bottom")
    # less the back's groove: 9 x 6 through the side (720, #419) and along the bottom (564)
    # (measured on the shop's 19.05 boards, 600.075 deep)
    assert abs(side - 9738872) < 100, side
    assert abs(bottom - 6586800) < 100, bottom
    notes = [p.get("note", "") for p in results[2]["result"]["parts"]]
    assert any("finger jointed" in n for n in notes), results[2]["result"]["parts"]
    assert hardware(results[2]) == {}, hardware(results[2])



def test_finger_joints_on_corner_cabinets(approval):
    # F: an L with finger joints, B the same butted. The fingers only move material between
    # the boards they join: with no overlap and no gap the boards hold as much wood together as
    # the butted ones, board by board summed. P: over a plinth board the bottom is butted, the
    # top fingered. D: a right diagonal.
    shell = ("Side L", "Side R", "Back", "Back return", "Bottom", "Top")
    corner = {"shelves": 0, "plinth": 0, "place": "origin"}
    results = designed(approval, {"joints": "finger"},
                       [plugin(approval, "corner", {"name": "F", **corner}),
                        plugin(approval, "corner", {"name": "P", **corner, "plinth": 100, "plinth_type": "board"}),
                        plugin(approval, "corner", {"name": "D", "shape": "diagonal", "corner": "right", **corner}),
                        setting(approval, {"joints": "none"}),
                        plugin(approval, "corner", {"name": "B", **corner}),
                        MEASURE, {"command": "document.inspect", "params": {"bodies": False, "timeline": True}}])
    measure = results[4]
    total = lambda name: sum(volume(measure, f"{name} {part}") for part in shell)
    assert abs(total("F") - total("B")) < 50, (total("F"), total("B"))
    # the bottom runs through to the outsides: as wide as the cabinet, its corners cut
    box = boxes(measure)
    assert box["F Bottom"][0] == box["F Side L"][0] and box["F Bottom"][4] == box["F Back"][4], box["F Bottom"]
    assert box["F Back"][0] == box["F Bottom"][0] and box["F Back"][3] == box["F Side R"][3], box["F Back"]
    assert volume(measure, "F Side R") < volume(measure, "B Side R")  # the back's and bottom's fingers
    # over a plinth: the bottom inside the uprights, butted
    assert box["P Bottom"][0] > box["P Side L"][0] and box["P Top"][0] == box["P Side L"][0], (box["P Bottom"], box["P Top"])
    assert box["D Back"][3] == box["D Side R"][3], box["D Back"]
    assert not [f["name"] for f in results[5]["timeline"] if f["warning"] or f["error"]]

def test_biscuits(approval):
    # #20 slots, 62 x 4 mm, 13 mm into each board: 3 a joint, 6 in each side; N without any.
    # A corner cabinet with Dominos.
    results = designed(approval, {"joints": "biscuit"}, [plugin(approval, "cabinet", {"name": "B", "shelves": 0, "place": "origin"}),
                   setting(approval, {"joints": "none"}),
                   plugin(approval, "cabinet", {"name": "N", "shelves": 0, "place": "origin"}),
                   setting(approval, {"joints": "biscuit", "biscuit": "domino"}),
                   plugin(approval, "corner", {"name": "C", "shelves": 0, "place": "origin"}),
                   MEASURE, plugin(approval, "cutlist")])
    # (4 a joint at the shop's 600.075 depth, measured)
    assert abs(volume(results[3], "N Side L") - volume(results[3], "B Side L") - 25147) < 50
    assert abs(volume(results[3], "N Bottom") - volume(results[3], "B Bottom") - 25131) < 50
    listed = hardware(results[4])
    assert listed["Biscuit, #20"] == 16 and listed["Domino, 5 x 30 mm"] == 47, listed


def test_cam_locks_and_pocket_screws(approval):
    # K: cam locks, 3 a joint: the bolt's thread in the side, its shank and the 15 mm cam in the
    # bottom, the cam from the bottom's top face. P: pocket screws from under the bottom, at 15
    # degrees, out of the middle of its end into the side.
    results = designed(approval, {"joints": "cam"}, [plugin(approval, "cabinet", {"name": "K", "shelves": 0, "place": "origin"}),
                   setting(approval, {"joints": "pocket"}),
                   plugin(approval, "cabinet", {"name": "P", "shelves": 0, "place": "origin"}),
                   MEASURE, faces("K Bottom"), faces("P Side L"), plugin(approval, "cutlist"),
                   {"command": "document.inspect", "params": {"bodies": False, "timeline": True}}])
    measure = results[2]
    assert cylinders(measure, "K Side L") == 8 and cylinders(measure, "K Bottom") >= 16
    cams = holes(results[3], 7.5)
    # 24 mm in from the side (35 mm bolt less 11 mm of thread), half way down from the top face
    assert len(cams) == 8 and all(abs(abs(c[0]) - 256.5) < 1 for c in cams), cams
    assert all(9 < c[2] < 18 for c in cams), cams
    assert cylinders(measure, "P Bottom") == 16 and cylinders(measure, "P Side L") == 8
    tips = holes(results[4], 1.75)
    # into the side, rising (falling at the top) from the boards' middles at 9.525 and 866.775
    assert len(tips) == 8 and all(-300 < t[0] < -280.95 and (9 < t[2] < 14 or 862 < t[2] < 867) for t in tips), tips
    listed = hardware(results[5])
    assert listed == {"Cam lock and bolt, 15 mm": 16, "Pocket screw, 32 mm": 16}, listed
    assert not [f["name"] for f in results[6]["timeline"] if f["warning"] or f["error"]]


def test_without_pins_the_shelves_are_fixed_and_joined(approval):
    # F: no shelf pins, so two compartments of two fixed shelves, doweled (the inside's method)
    # to the sides and the divider: 3 a joint, the shelves right of the divider 2, between the
    # others' holes. G: a fixed shelf in a dado, 6 mm longer at each end.
    results = designed(approval, {"joints": "none"},
                       [plugin(approval, "cabinet", {"name": "F", "width": 1200, "dividers": 1, "shelves": 2, "place": "origin"}),
                        setting(approval, {"joints": "dado", "joints_inner": "dado"}),
                        plugin(approval, "cabinet", {"name": "G", "shelves": 1, "place": "origin"}),
                   MEASURE, faces("F Divider 1"), plugin(approval, "cutlist"),
                   select("F Top"), plugin(approval, "edit", {"shelf_pins": "yes"}), MEASURE])
    measure = results[2]
    assert cylinders(measure, "F Side L") == 12 and cylinders(measure, "F Side R") == 12, cylinders(measure, "F Side L")
    assert cylinders(measure, "F Divider 1") == 28, cylinders(measure, "F Divider 1")
    # the shop's confirmat inside (measured): the shelves right of the divider take fewer
    assert (cylinders(measure, "F Shelf 2.1"), cylinders(measure, "F Shelf 1.2")) == (8, 12), (cylinders(measure, "F Shelf 2.1"), cylinders(measure, "F Shelf 1.2"))
    # in the divider, the two sides' holes at a shelf do not meet: different depths along it
    ys = sorted({h[1] for h in holes(results[3], 3.5) if 100 < h[2] < 700})  # confirmat, 7 mm
    assert len(ys) == 8, ys
    assert hardware(results[4]) == {"Confirmat screw, 7 x 50 mm": 52}, hardware(results[4])  # the shop's inside method
    box = boxes(measure)
    assert box["G Shelf 1"][0] == -286.95 and box["G Shelf 1"][3] == 286.95, box["G Shelf 1"]
    # Edit to shelf pins: adjustable, no joints, pin rows
    assert cylinders(results[7], "F Shelf 1.1") == 0 and cylinders(results[7], "F Side L") > 6, (cylinders(results[7], "F Shelf 1.1"), cylinders(results[7], "F Side L"))


def test_fastener_models_sit_in_their_holes(approval):
    # Fastener models Shown: a body in each dowel hole (3 a joint, 4 joints), copied along by one
    # pattern of bodies; the boards, the cut list and the hardware are the same as without them.
    # None (the default), or Hardware models None: no models. Cam locks: a bolt and a cam each.
    def made(settings, joints="dowels"):
        results = designed(approval, {"joints": joints, **settings},
                           [plugin(approval, "cabinet", {"name": "D", "shelves": 0, "place": "origin"}),
                            MEASURE, plugin(approval, "cutlist")])
        fasteners = {b["name"]: b for b in results[1]["bodies"] if model(b["name"]) and not b["name"].startswith("HW ")}
        return fasteners, boxes(results[1]), results[2]["result"]
    on, boards_on, listed_on = made({"fastener_models": "on"})
    assert len(on) == 16, sorted(on)  # 4 a joint at the shop's depth
    dowel = on["D joint Side L Bottom dowels fastener"]
    # 8 x 37 mm, across the side's inner face at x = -280.95, at the bottom's middle (z 9.525)
    assert abs(dowel["volume_mm3"] - 3.14159 * 16 * 37) < 30, dowel["volume_mm3"]
    lo, hi = dowel["bbox"]["min"], dowel["bbox"]["max"]
    assert lo[0] < -280.95 < hi[0] and abs((lo[2] + hi[2]) / 2 - 9.525) < 0.01, dowel["bbox"]
    off, boards_off, listed_off = made({})
    assert not off and boards_on == boards_off and listed_on["csv"] == listed_off["csv"]
    assert listed_on["hardware"] == listed_off["hardware"]
    assert not made({"hardware_models": "off", "fastener_models": "on"})[0]
    cams = made({"fastener_models": "on"}, "cam")[0]
    assert len(cams) == 2 * 16 and "D joint Side L Bottom cam housing fastener (2)" in cams, sorted(cams)
