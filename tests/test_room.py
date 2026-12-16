"""Import room: the cabinets of a room file, each on its wall."""
from helpers import *


def test_a_room_file_builds_its_cabinets_on_their_walls(approval):
    folder = ROOT / "dist" / "rooms"
    with own_profile(folder) as install:
        grant = {"name": "rooms", "path": str(folder), "read": True, "write": False}
        install["params"]["approve"]["folders"].append(grant)
        shutil.copy(ROOT / "tests" / "fixtures" / "room.json", folder / "room.json")
        results = cli([install, {"command": "document.units", "params": {"units": "in"}},
                       plugin(approval, "room", {"file": "room"}), MEASURE,
                       plugin(approval, "edit", {"selection": [{"type": "body", "name": "Tall 1 Side L"}], "shelves": 3}), MEASURE])
        room = results[2]["result"]
        assert [c["name"] for c in room["cabinets"]] == ["Tall 1", "Tall 2", "Base 1", "Base 2", "Upper 1"], room
        box = {name: [round(v / 25.4, 3) for v in b] for name, b in boxes(results[3]).items()}
        # the left wall at x = 0, its run from y = 0 along +y; 18 deep into the room
        assert box["Tall 1 Side L"] == [0, 0, 0, 18, 0.75, 84], box["Tall 1 Side L"]
        assert box["Tall 1 Side R"] == [0, 35.25, 0, 18, 36, 84], box["Tall 1 Side R"]
        assert box["Tall 2 Side R"] == [0, 53.25, 0, 18, 54, 84], box["Tall 2 Side R"]
        # the right wall at x = 96, its run from y = 80 along -y, a 30 in gap in it
        assert box["Base 1 Side L"] == [72, 79.25, 0, 96, 80, 34.5], box["Base 1 Side L"]
        assert box["Base 2 Side L"] == [72, 25.25, 0, 96, 26, 34.5], box["Base 2 Side L"]
        assert box["Upper 1 Side L"] == [84, 79.25, 54, 96, 80, 84], box["Upper 1 Side L"]
        assert box["Tall 1 Door L"][0] >= 18, box["Tall 1 Door L"]  # the fronts face the room
        # an imported cabinet is an ordinary one: Edit builds it again where it stands
        after = {name: [round(v / 25.4, 3) for v in b] for name, b in boxes(results[5]).items()}
        assert after["Tall 1 Side L"] == box["Tall 1 Side L"] and "Tall 1 Shelf 4" not in after
        assert after["Tall 2 Side R"] == box["Tall 2 Side R"], after["Tall 2 Side R"]


def test_a_second_import_is_refused(approval):
    folder = ROOT / "dist" / "rooms"
    with own_profile(folder) as install:
        grant = {"name": "rooms", "path": str(folder), "read": True, "write": False}
        install["params"]["approve"]["folders"].append(grant)
        shutil.copy(ROOT / "tests" / "fixtures" / "room.json", folder / "room.json")
        error = refused([install, plugin(approval, "room", {"file": "room"}), plugin(approval, "room", {"file": "room"})])
        assert "Tall 1 is already in the design" in str(error), error
