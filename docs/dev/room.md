# Import room

Entry `room` (menu Import room): builds the cabinets of one room from a JSON file, so that an
estimate or a takeoff does not have to be typed in again. It is on this branch only, not upstream;
the manifest has no `updates` here, as an upstream release would take the function away.

- `src/room/` turns the file into Cabinet runs (`room::cabinets`); `lib.rs` checks every one
  (`cabinet::checked`, the material, the name not taken) before it builds the first, then runs the
  Cabinet entry for each. The first cabinet of a run, and one after a gap, is moved to its place on
  the wall and grounded; each other is Place Right of the one before, linked as usual. What comes
  out is ordinary cabinets: Edit, Apply settings and the cut list take them.
- The file is read through the folder grant `rooms` (read only), approved at install. It is a job
  entry (about 30 host calls a cabinet), so it has no Preview.

## The file

```json
{
  "format": "cabinet-room", "version": 1, "units": "in",
  "job": {"number": "1234-A", "room": "Kitchen"},
  "defaults": {"thickness": 0.75},
  "walls": [{"name": "East", "at": [120, 96], "angle": -90}],
  "runs": [
    {"wall": "East", "start": 0, "height": 34.5, "depth": 24, "toe_kick": 4, "cabinets": [
      {"name": "Base 1", "width": 24, "doors": 1},
      {"gap": 30},
      {"name": "Base 2", "width": 36, "doors": 2}]},
    {"wall": "East", "bottom": 54, "height": 30, "depth": 12, "cabinets": [
      {"name": "Upper 1", "width": 24, "doors": 1}]}
  ]
}
```

- `units`: `in` or `mm`, for every length in the file but `reveal` (always mm).
- A wall's `at` is its left end as you face it, on the floor; `angle` turns its cabinets (0: the
  wall runs along +X and they face -Y), a quarter turn only, as Place measures sides by world boxes.
- A run stands `start` along its wall (0) and `bottom` off the floor (0), its cabinets left to
  right. `height` includes `toe_kick`.
- A cabinet needs a `name` of its own and a `width`. The other fields (`room::FIELDS`) are
  Cabinet's, on the cabinet, its run or `defaults`, the nearest wins; one left out takes Woodwork
  settings' value. An unknown field is refused.
- `job` goes into the reply as it is. Extra keys on a wall are ignored.

Not there yet: corner cabinets, worktops, end panels and fillers, the walls themselves.
