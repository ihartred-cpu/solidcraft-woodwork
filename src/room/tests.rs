use super::*;

fn room() -> Value {
    json!({
        "format": "cabinet-room", "version": 1, "units": "in",
        "defaults": {"shelves": 2, "thickness": 0.75},
        "walls": [{"name": "A", "at": [0, 0], "angle": 90}, {"name": "B", "at": [84, 100], "angle": -90}],
        "runs": [
            {"wall": "A", "start": 10, "height": 94, "depth": 18, "toe_kick": 4, "cabinets": [
                {"name": "T1", "width": 40, "doors": 2},
                {"name": "T2", "width": 20, "doors": 1, "shelves": 5}]},
            {"wall": "B", "bottom": 60, "height": 34, "depth": 16, "cabinets": [
                {"name": "U1", "width": 30}, {"gap": 30}, {"name": "U2", "width": 30}]}]
    })
}

fn near(at: [f64; 3], inches: [f64; 3]) {
    for (a, b) in at.iter().zip(inches) {
        assert!((a - b * 25.4).abs() < 1e-6, "{at:?} is not {inches:?} in");
    }
}

#[test]
fn each_run_starts_on_its_wall_and_the_rest_follow() {
    let all = cabinets(&room()).unwrap();
    let starts: Vec<_> = all.iter().map(|c| c.start.is_some()).collect();
    assert_eq!(starts, [true, false, true, true]); // a gap starts again
                                                   // wall A runs along +Y, its cabinets into the room along +X
    let first = all[0].start.as_ref().unwrap();
    near(first.at, [9.0, 30.0, 0.0]);
    assert_eq!(first.turn, 90);
    // wall B runs along -Y, its cabinets into the room along -X
    let upper = all[2].start.as_ref().unwrap();
    near(upper.at, [76.0, 85.0, 60.0]);
    near(all[3].start.as_ref().unwrap().at, [76.0, 25.0, 60.0]);
}

#[test]
fn the_nearest_value_wins_and_the_toe_kick_is_the_plinth() {
    let all = cabinets(&room()).unwrap();
    assert_eq!(all[0].params["shelves"], 2);
    assert_eq!(all[1].params["shelves"], 5);
    assert_eq!(all[1].params["plinth"], 4.0);
    assert_eq!(all[2].params["plinth"], 0.0);
    assert!(all[1].params.get("toe_kick").is_none());
    assert_eq!(all[1].params["units"], "in");
}

#[test]
fn what_cannot_be_built_is_refused_by_name() {
    let refused = |change: fn(&mut Value)| {
        let mut file = room();
        change(&mut file);
        cabinets(&file).unwrap_err()
    };
    let e = refused(|f| f["runs"][0]["cabinets"][0]["dors"] = json!(2));
    assert_eq!(e, "T1: unknown field `dors`");
    let e = refused(|f| f["runs"][0]["wall"] = json!("C"));
    assert_eq!(e, "run 1: no wall `C`");
    let e = refused(|f| f["runs"][0]["cabinets"][1]["name"] = json!("T1"));
    assert!(e.starts_with("two cabinets named T1"), "{e}");
    let e = refused(|f| f["walls"][0]["angle"] = json!(45));
    assert!(e.contains("quarter turn"), "{e}");
    let e = refused(|f| f["units"] = json!("ft"));
    assert!(e.contains("in or mm"), "{e}");
    let e = refused(|f| f["format"] = json!("walls"));
    assert!(e.starts_with("not a room file"), "{e}");
    let e = refused(|f| f["runs"] = json!([]));
    assert_eq!(e, "the room file has no cabinets");
}

#[test]
fn the_file_is_a_name_in_the_folder() {
    let name = |file: &str| file_name(&json!({ "file": file }));
    assert_eq!(name(" pantry "), Ok("pantry.json".into()));
    assert_eq!(
        name("1234-A kitchen.JSON"),
        Ok("1234-A kitchen.JSON".into())
    );
    assert!(name("../pantry").is_err() && name("").is_err() && name("a/b").is_err());
}
