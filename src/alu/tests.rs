use super::*;
use serde_json::json;

#[test]
fn hinges_follow_elements_chart_by_height_and_weight() {
    let af016 = profile("AF016");
    // a 15 x 30 in satin door: 2 by height, about 6.5 lb
    assert_eq!(hinges(af016, "satin", 381.0, 762.0), 2);
    // 36 in high takes a third
    assert_eq!(hinges(af016, "satin", 381.0, 914.4), 3);
    // 30 x 34 in is under 35-1/2 in but over 15 lb: a third by weight
    assert!(weight(af016, "satin", 762.0, 863.6) > 15.0);
    assert_eq!(hinges(af016, "satin", 762.0, 863.6), 3);
    // the same door in resin is light enough for two
    assert_eq!(hinges(af016, "resin", 762.0, 863.6), 2);
    // 90 in high: five
    assert_eq!(hinges(af016, "resin", 400.0, 2286.0), 5);
}

#[test]
fn parse_reads_the_settings_and_refuses_what_element_does_not_make() {
    let p = json!({"front_style": "aluminum", "alu_profile": "AF017", "alu_finish": "X", "alu_insert": "mirror"});
    let alu = parse(&p, 400.0, 700.0).unwrap().unwrap();
    assert_eq!(
        (alu.profile, alu.finish, alu.insert, alu.hinges),
        ("AF017", "X", "mirror", 2)
    );
    // defaults: AF016, gunmetal, satin
    let alu = parse(&json!({"front_style": "aluminum"}), 400.0, 700.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        (alu.profile, alu.finish, alu.insert),
        ("AF016", "gunmetal", "satin")
    );
    assert_eq!(
        parse(&json!({"front_style": "glass"}), 400.0, 700.0),
        Ok(None)
    );
    let bad = json!({"front_style": "aluminum", "alu_finish": "pink"});
    assert!(parse(&bad, 400.0, 700.0)
        .unwrap_err()
        .contains("alu_finish"));
    let p = json!({"front_style": "aluminum"});
    assert!(parse(&p, 120.0, 700.0)
        .unwrap_err()
        .contains("5-1/2 to 96 in"));
    assert!(parse(&p, 400.0, 2500.0)
        .unwrap_err()
        .contains("5-1/2 to 96 in"));
    assert!(parse(&p, 800.0, 2000.0).unwrap_err().contains("16 sq ft"));
}

#[test]
fn cups_stand_three_and_a_half_inches_from_the_ends() {
    assert_eq!(
        cups("Z0", "Z1", 3),
        [
            "Z0 + 88.9 mm + (Z1 - (Z0) - 2*88.9 mm) * 0 / 2",
            "Z0 + 88.9 mm + (Z1 - (Z0) - 2*88.9 mm) * 1 / 2",
            "Z0 + 88.9 mm + (Z1 - (Z0) - 2*88.9 mm) * 2 / 2",
        ]
    );
}

#[test]
fn the_insert_names_its_door_and_the_order() {
    let (door, p, finish, insert) = insert("Base Door L AF016 gunmetal satin glass").unwrap();
    assert_eq!(
        (door, p.key, finish, insert),
        ("Base Door L", "AF016", "gunmetal", "satin")
    );
    // a shaker glass door's pane is not one
    assert!(super::insert("Base Door L glass").is_none());
    assert!(is_bar("Base Door L alu rail top"));
    assert!(!is_bar("Base Door L"));
    // 15-1/2 x 29-1/2 in insert: a 16 x 30 in door
    let (item, n) = order(p, finish, insert, 393.7, 749.3);
    assert_eq!(n, 2);
    assert!(item.contains("AF016, 16 in x 30 in, Gunmetal black (confirm the code)"));
    assert!(item.contains("insert Satin glass 4 mm 15-1/2 in x 29-1/2 in"));
    assert!(item.contains("cup centres 3-1/2 in"));
    assert_eq!(inches(20.6375), "13/16 in");
}
