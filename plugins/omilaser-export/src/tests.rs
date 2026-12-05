//! The exporter run whole against a host that answers as SolidCraft 0.51.2 answered for a small
//! design (`document.inspect`, `component.list`, `parameters.list`, `sketch.inspect`), and the
//! manifest it ships with.

use crate::export::{self, NO_PARTS};
use omicore::{Failure, Host, Level};
use serde_json::{json, Value};

/// A host that answers each command with what it was given for it; `sketch.inspect` by the
/// sketch's id.
#[derive(Default)]
pub struct Canned {
    pub replies: Vec<(String, Value)>,
    pub sketches: Vec<(u64, Value)>,
    pub logs: Vec<String>,
    pub calls: Vec<String>,
    /// Progress reports, which SolidCraft counts as host calls.
    pub reports: usize,
}

impl Host for Canned {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        self.calls.push(command.to_owned());
        assert!(crate::COMMANDS.contains(&command), "{command} is not in the manifest's commands");
        if command == "sketch.inspect" {
            let id = args["sketch"].as_u64().expect("sketches are read by id");
            return self.sketches.iter().find(|(i, _)| *i == id).map(|(_, r)| r.clone()).ok_or_else(|| Failure::Command(command.into(), format!("no sketch {id}")));
        }
        self.replies.iter().find(|(c, _)| c == command).map(|(_, r)| r.clone()).ok_or_else(|| Failure::Command(command.into(), "not canned".into()))
    }
    fn progress(&mut self, fraction: f32, _message: &str) {
        assert!((0.0..=1.0).contains(&fraction));
        self.reports += 1;
    }
    fn cancelled(&mut self) -> bool {
        false
    }
    fn open_form(&mut self, _entry: &str, _params: &Value) -> Result<(), Failure> {
        panic!("an exporter opens no form")
    }
    fn log(&mut self, level: Level, message: &str) {
        assert_eq!(level, Level::Warn);
        self.logs.push(message.to_owned());
    }
}

fn plane(z: f64) -> Value {
    json!({"origin": [0.0, 0.0, z], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]})
}

fn line(a: [f64; 2], b: [f64; 2]) -> Value {
    json!({"type": "line", "construction": false, "start_at": a, "end_at": b})
}

/// A design of two parts as OmiLaser makes them: a deck (an outline with a rounded corner and a
/// hole, a fold line and a wavy score, an engraved patch with settings of its own) and a wheel.
pub fn deck_and_wheel() -> Canned {
    let identity = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let moved = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [60.0, 0.0, 0.0, 1.0]];
    let text = |n: &str, t: &str| json!({"name": n, "expression": t, "text": t, "unit": "text", "value": null});
    let number = |n: &str, v: f64| json!({"name": n, "value": v, "unit": ""});
    let replies = vec![
        (
            "document.inspect".into(),
            json!({"name": "Rover deck", "sketches": [
                {"id": 3, "name": "Deck laser cut", "status": "solved"},
                {"id": 4, "name": "Deck outline", "status": "solved"},
                {"id": 5, "name": "Deck laser score", "status": "solved"},
                {"id": 6, "name": "Deck laser engrave 40% 30 mm/s", "status": "solved"},
                {"id": 9, "name": "Wheel laser cut", "status": "solved"},
            ]}),
        ),
        (
            "component.list".into(),
            json!({"components": [
                {"id": 0, "name": "Rover deck", "parent": null, "sketches": [], "occurrences": []},
                {"id": 1, "name": "Deck", "parent": 0, "sketches": ["Deck laser cut", "Deck outline", "Deck laser score", "Deck laser engrave 40% 30 mm/s"],
                 "occurrences": [{"id": 2, "component": 1, "parent": 0, "name": "Deck:1", "transform": identity}]},
                {"id": 7, "name": "Wheel", "parent": 0, "sketches": ["Wheel laser cut"],
                 "occurrences": [{"id": 8, "component": 7, "parent": 0, "name": "Wheel:1", "transform": moved}]},
            ]}),
        ),
        (
            "parameters.list".into(),
            json!({"parameters": [
                text("laser_machine", "diode"), number("laser_watts", 10.0), number("laser_kerf", 0.1), text("laser_kerf_in", "geometry"),
                text("laser_material", "plywood"), number("laser_sheet", 3.0),
                number("laser_cut_power", 100.0), number("laser_cut_speed", 3.0), number("laser_cut_passes", 2.0),
                number("laser_score_power", 80.0), number("laser_score_speed", 30.0), number("laser_score_passes", 1.0),
                number("laser_engrave_power", 90.0), number("laser_engrave_speed", 60.0), number("laser_engrave_passes", 1.0),
                number("laser_engrave_interval", 0.1),
                text("laser_layer_cut", "C02"), text("laser_layer_score", "C01"), text("laser_layer_engrave", "C00"), text("laser_layer_note", "T1"),
                number("width", 40.0),
            ]}),
        ),
    ];
    let sketches = vec![
        (
            3,
            json!({"name": "Deck laser cut", "status": "solved", "plane": plane(0.0), "curves": [
                line([0.0, 0.0], [35.0, 0.0]),
                {"type": "arc", "construction": false, "center_at": [35.0, 5.0], "start_at": [35.0, 0.0], "end_at": [40.0, 5.0], "radius": 5.0},
                line([40.0, 5.0], [40.0, 20.0]), line([40.0, 20.0], [0.0, 20.0]), line([0.0, 20.0], [0.0, 0.0]),
                {"type": "circle", "construction": false, "center_at": [10.0, 10.0], "radius": 1.6},
            ]}),
        ),
        (
            5,
            json!({"name": "Deck laser score", "status": "solved", "plane": plane(3.0), "curves": [
                line([20.0, 2.0], [20.0, 18.0]),
                {"type": "spline", "construction": false, "control": false, "degree": 3, "periodic": false, "points_at": [[25.0, 4.0], [28.0, 8.0], [31.0, 6.0], [34.0, 12.0]], "tangent_handles": []},
            ]}),
        ),
        (
            6,
            json!({"name": "Deck laser engrave 40% 30 mm/s", "status": "solved", "plane": plane(3.0), "curves": [
                {"type": "spline", "construction": false, "control": false, "degree": 3, "periodic": true, "points_at": [[25.0, 12.0], [30.0, 12.0], [30.0, 17.0], [25.0, 17.0], [25.0, 12.0]], "tangent_handles": []},
            ]}),
        ),
        (9, json!({"name": "Wheel laser cut", "status": "solved", "plane": plane(0.0), "curves": [{"type": "circle", "construction": false, "center_at": [0.0, 0.0], "radius": 15.0}]})),
    ];
    Canned { replies, sketches, ..Canned::default() }
}

/// A design as OmiLaser's Engrave jig and Layout leave it: a gear and a 1 × 2 engraving jig, each
/// at the origin where it was made, the jig's artwork (a serial scored on each pocket, and its
/// crosshair on the tool layer) over it, and a 100 × 80 layout sheet at x = 200 holding a copy
/// of each, the gear at (15, 15) and the jig at (35, 5). With `laid_out` false, no layout.
pub fn jig_and_gear(laid_out: bool) -> Canned {
    let shift = |x: f64, y: f64| json!([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [x, y, 0.0, 1.0]]);
    let occ = |id: u64, parent: u64, x: f64, y: f64| json!({"id": id, "parent": parent, "transform": shift(x, y)});
    let mut sketches = vec![
        json!({"id": 3, "name": "Gear laser cut"}),
        json!({"id": 5, "name": "Engrave jig 1x2 laser cut"}),
        json!({"id": 6, "name": "Engrave jig 1x2 laser score"}),
        json!({"id": 7, "name": "Engrave jig 1x2 laser note"}),
        json!({"id": 9, "name": "Engrave jig 1x2 artwork laser score"}),
        json!({"id": 10, "name": "Engrave jig 1x2 artwork laser note"}),
    ];
    let mut components = vec![
        json!({"id": 0, "name": "Jig parts", "sketches": [], "occurrences": []}),
        json!({"id": 1, "name": "Gear", "sketches": ["Gear laser cut"], "occurrences": [occ(2, 0, 0.0, 0.0)]}),
        json!({"id": 4, "name": "Engrave jig 1x2", "sketches": ["Engrave jig 1x2 laser cut", "Engrave jig 1x2 laser score", "Engrave jig 1x2 laser note"], "occurrences": [occ(11, 0, 0.0, 0.0)]}),
        json!({"id": 8, "name": "Engrave jig 1x2 artwork", "sketches": ["Engrave jig 1x2 artwork laser score", "Engrave jig 1x2 artwork laser note"], "occurrences": [occ(12, 0, 0.0, 0.0)]}),
    ];
    if laid_out {
        sketches.push(json!({"id": 14, "name": "Layout sheet 1 laser note"}));
        components.push(json!({"id": 13, "name": "Layout sheet 1", "sketches": ["Layout sheet 1 laser note"], "occurrences": [occ(15, 0, 200.0, 0.0)]}));
        components[1]["occurrences"].as_array_mut().unwrap().push(occ(16, 13, 15.0, 15.0));
        components[2]["occurrences"].as_array_mut().unwrap().push(occ(17, 13, 35.0, 5.0));
    }
    let mut h = deck_and_wheel();
    h.replies[0].1 = json!({"name": "Jig parts", "sketches": sketches});
    h.replies[1].1 = json!({"components": components});
    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| vec![line([x0, y0], [x1, y0]), line([x1, y0], [x1, y1]), line([x1, y1], [x0, y1]), line([x0, y1], [x0, y0])];
    let cross = |x: f64, y: f64| vec![line([x - 3.0, y], [x + 3.0, y]), line([x, y - 3.0], [x, y + 3.0])];
    let mut jig = rect(0.0, 0.0, 60.0, 30.0);
    jig.extend(rect(8.0, 8.0, 26.0, 22.0));
    jig.extend(rect(34.0, 8.0, 52.0, 22.0));
    let serials = vec![line([14.0, 15.0], [20.0, 15.0]), line([40.0, 15.0], [46.0, 15.0])];
    let mut targets = cross(4.0, 4.0);
    targets.extend(cross(56.0, 26.0));
    h.sketches = vec![
        (3, json!({"name": "Gear laser cut", "status": "solved", "plane": plane(0.0), "curves": [{"type": "circle", "construction": false, "center_at": [0.0, 0.0], "radius": 10.0}]})),
        (5, json!({"name": "Engrave jig 1x2 laser cut", "status": "solved", "plane": plane(0.0), "curves": jig})),
        (6, json!({"name": "Engrave jig 1x2 laser score", "status": "solved", "plane": plane(3.0), "curves": targets})),
        (7, json!({"name": "Engrave jig 1x2 laser note", "status": "solved", "plane": plane(3.0), "curves": targets})),
        (9, json!({"name": "Engrave jig 1x2 artwork laser score", "status": "solved", "plane": plane(8.0), "curves": serials})),
        (10, json!({"name": "Engrave jig 1x2 artwork laser note", "status": "solved", "plane": plane(8.0), "curves": targets})),
        (14, json!({"name": "Layout sheet 1 laser note", "status": "solved", "plane": plane(3.0), "curves": rect(0.0, 0.0, 100.0, 80.0)})),
    ];
    h
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).expect("UTF-8")
}

#[test]
fn the_manifest_declares_two_export_slots_and_only_read_commands() {
    let m: Value = serde_json::from_str(&crate::plugin_json()).expect("plugin.json is JSON");
    assert_eq!((&m["id"], &m["name"], &m["version"], &m["min_host_version"]), (&json!("omilaser-export"), &json!("OmiLaser Export"), &json!("0.51.0"), &json!("0.51.0")));
    assert_eq!((&m["capabilities"], &m["updates"]), (&json!(["formats@0.2"]), &json!({"github": "omigamedev/omilaser-export"})));
    assert_eq!(m["runtime"]["module"], json!("omilaser-export.wasm"));
    assert_eq!(m["runtime"]["commands"], json!(crate::COMMANDS));
    let entries = m["runtime"]["entries"].as_array().unwrap();
    let slots: Vec<(&str, &str, &Value)> = entries.iter().map(|e| (e["name"].as_str().unwrap(), e["label"].as_str().unwrap(), &e["extensions"])).collect();
    assert_eq!(slots, vec![("lbrn2", "LightBurn project", &json!(["lbrn2"])), ("svg", "Laser SVG", &json!(["svg"]))]);
    assert!(entries.iter().all(|e| e["kind"] == json!("exporter")));
    assert!(m["description"].as_str().unwrap().len() <= 240, "SolidCraft takes descriptions of at most 240 characters");
    // A script that leaves the placement out keeps the sheet's size and gap.
    for s in export::slots() {
        assert!(omicore::schema::dropped_when_left_out(&s.entry).is_empty(), "{}", s.entry.name);
    }
}

#[test]
fn a_lightburn_project_has_each_role_on_its_layer_with_the_profiles_settings() {
    let mut h = deck_and_wheel();
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({})).unwrap());
    // Engraving first (the patch's own settings on a free layer), scoring, then the cut, then T1.
    let settings: Vec<&str> = lbrn.match_indices("<CutSetting type=").map(|(i, _)| &lbrn[i + 18..i + 22]).collect();
    assert_eq!(settings, ["Scan", "Cut\"", "Cut\"", "Tool"], "{lbrn}");
    for expected in [
        "<index Value=\"3\"/>\n        <name Value=\"Engrave 40% 30 mm/s\"/>\n        <minPower Value=\"40\"/>\n        <maxPower Value=\"40\"/>\n        <speed Value=\"30\"/>",
        "<index Value=\"1\"/>\n        <name Value=\"Score\"/>\n        <minPower Value=\"80\"/>\n        <maxPower Value=\"80\"/>\n        <speed Value=\"30\"/>",
        "<index Value=\"2\"/>\n        <name Value=\"Cut\"/>\n        <minPower Value=\"100\"/>\n        <maxPower Value=\"100\"/>\n        <speed Value=\"3\"/>\n        <kerf Value=\"0\"/>\n        <priority Value=\"2\"/>\n        <numPasses Value=\"2\"/>",
        "<index Value=\"30\"/>\n        <name Value=\"T1\"/>",
    ] {
        assert!(lbrn.contains(expected), "{expected}\n{lbrn}");
    }
    // Two parts, each a group: the deck's outline (5 pieces, the arc as two Béziers), its hole,
    // its fold line and wave, the engraved patch; the wheel. The sketch named otherwise is not read.
    assert_eq!(lbrn.matches("<Shape Type=\"Group\">").count(), 2);
    assert_eq!(lbrn.matches("CutIndex=\"2\"").count(), 3, "outline, hole, wheel");
    assert_eq!(lbrn.matches("CutIndex=\"1\"").count(), 2, "fold line and wave");
    assert_eq!(lbrn.matches("CutIndex=\"3\"").count(), 1, "the patch");
    // The outline: a line, the quarter round corner as two Béziers, three lines back to the start.
    assert!(lbrn.contains("<PrimList>L0 1B1 2B2 3L3 4L4 5L5 0</PrimList>"), "the outline with its rounded corner:\n{lbrn}");
    assert!(!h.calls.iter().any(|c| c == "sketch.inspect") || !lbrn.contains("Deck outline"));
    // One sheet's outline on T1; no warnings, so the notes don't show on opening.
    assert_eq!(lbrn.matches("<Shape Type=\"Rect\" CutIndex=\"30\" W=\"400\" H=\"400\" Cr=\"0\">").count(), 1);
    assert!(lbrn.contains("<Notes ShowOnLoad=\"0\" Notes=\"OmiLaser Export 0.51.0: Rover deck&#10;Parts: Deck, Wheel (in rows on 1 sheet of 400 × 400 mm, 3 mm apart)"), "{lbrn}");
    assert!(h.logs.is_empty(), "{:?}", h.logs);
}

#[test]
fn rows_start_at_the_sheets_lower_left_corner_and_keep_the_parts_apart() {
    let mut h = deck_and_wheel();
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({"placement": "rows", "gap": 5, "notes": false})).unwrap());
    // The wheel (30 mm tall) first at the corner, its centre 5 + 15 in; the deck to its right.
    assert!(lbrn.contains("<Shape Type=\"Ellipse\" CutIndex=\"2\" Rx=\"15\" Ry=\"15\">\n                <XForm>1 0 0 1 20 20</XForm>"), "{lbrn}");
    // The deck from x = 5 + 30 + 5 = 40; its corner's arc leaves the second vertex.
    assert!(lbrn.contains("<VertList>V40 5c0x1c1x1V75 5c0x76.3261c0y5c1x1V78.5355 6.4645"), "{lbrn}");
    assert!(!lbrn.contains("type=\"Tool\"") && !lbrn.contains("Type=\"Rect\""));
}

#[test]
fn as_the_design_lays_them_the_parts_keep_their_places() {
    let mut h = deck_and_wheel();
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({"placement": "design"})).unwrap());
    // The wheel lies at x = 60 in the design; the deck at the origin.
    assert!(lbrn.contains("Rx=\"15\" Ry=\"15\">\n                <XForm>1 0 0 1 60 0</XForm>"), "{lbrn}");
    assert!(lbrn.contains("<VertList>V0 0c0x1c1x1V35 0c0x36.3261c0y0c1x1"), "{lbrn}");
    // No sheets, so no outline; the notes say where the parts went.
    assert!(!lbrn.contains("Type=\"Rect\"") && lbrn.contains("(2 placements, where the design lays them flat)"));
}

#[test]
fn the_svg_is_in_millimetres_with_red_cuts_blue_scores_and_black_fills() {
    let mut h = deck_and_wheel();
    let svg = text(export::export(&mut h, "svg", &json!({"placement": "design"})).unwrap());
    // The page round both parts, 1 mm round: x from the deck's 0 to the wheel's 60 + 15, y from
    // the wheel's -15 to the deck's 20: 77 × 37 mm, its viewBox in the same millimetres.
    assert!(svg.contains("width=\"77mm\" height=\"37mm\" viewBox=\"0 0 77 37\""), "{svg}");
    assert_eq!(svg.matches("<path fill=\"none\" stroke=\"#FF0000\" stroke-width=\"0.1\"").count(), 2);
    assert_eq!(svg.matches("<path fill=\"none\" stroke=\"#0000FF\" stroke-width=\"0.1\"").count(), 1);
    assert_eq!(svg.matches("<path fill=\"#000000\" fill-rule=\"evenodd\" stroke=\"none\"").count(), 1);
    // The deck's corner (0, 0) is the page's (1, 21): Y down from the top at y = 20.
    // The rounded corner turns clockwise on the page, as Y runs down it: sweep flag 0.
    assert!(svg.contains(" M1 21 L36 21 A5 5 0 0 0 41 16 L41 1 L1 1 L1 21Z"), "{svg}");
    assert!(svg.contains("<title>Deck</title>") && svg.contains("<title>Wheel</title>"));
}

#[test]
fn a_design_without_laser_parts_is_refused_in_plain_words() {
    let mut h = deck_and_wheel();
    h.replies[0].1 = json!({"name": "Gearbox", "sketches": [{"id": 3, "name": "Housing outline"}]});
    match export::export(&mut h, "lbrn2", &json!({})) {
        Err(Failure::Unsupported(why)) => assert_eq!(why, NO_PARTS),
        other => panic!("{other:?}"),
    }
    // An unknown slot and a bad option are refused too.
    assert!(matches!(export::export(&mut deck_and_wheel(), "dxf", &json!({})), Err(Failure::Input("format", _))));
    assert!(matches!(export::export(&mut deck_and_wheel(), "svg", &json!({"gap": -1})), Err(Failure::Input("gap", _))));
}

#[test]
fn a_line_across_a_cut_outline_is_warned_about_and_the_outline_stays_closed() {
    let mut h = deck_and_wheel();
    // A centre line across the deck and an axis between two of its corners, drawn first: SolidCraft
    // reads a centerline back as an ordinary line, so the exporter can't tell one.
    let curves = h.sketches[0].1["curves"].as_array_mut().unwrap();
    curves.insert(0, line([20.0, -5.0], [20.0, 25.0]));
    curves.insert(0, line([0.0, 0.0], [40.0, 20.0]));
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({})).unwrap());
    // The outline closed as before; the two lines cut as drawn, strokes of their own.
    assert!(lbrn.contains("<PrimList>L0 1B1 2B2 3L3 4L4 5L5 0</PrimList>"), "{lbrn}");
    assert_eq!(lbrn.matches("CutIndex=\"2\"").count(), 5, "outline, hole, two lines, wheel");
    assert!(
        h.logs.iter().any(|w| w.contains("`Deck laser cut` has 2 lines that run inside its outline, cut through the part. SolidCraft does not tell an exporter which lines are centerlines")),
        "{:?}",
        h.logs
    );
    assert!(!h.logs.iter().any(|w| w.contains("open contour")), "{:?}", h.logs);
    // A line beside the part is cut as a line, and told as one.
    let mut h = deck_and_wheel();
    h.sketches[0].1["curves"].as_array_mut().unwrap().push(line([45.0, 0.0], [45.0, 20.0]));
    export::export(&mut h, "lbrn2", &json!({})).unwrap();
    assert_eq!(h.logs, ["The sketch `Deck laser cut` has an open contour: cut as a line, with no kerf offset. Close it to cut it as an outline"]);
}

#[test]
fn notes_on_the_cut_layer_go_on_t1_and_are_never_cut() {
    let mut h = deck_and_wheel();
    // The profile puts notes on C02, the cut layer.
    let params = h.replies[2].1["parameters"].as_array_mut().unwrap();
    let note = params.iter_mut().find(|p| p["name"] == "laser_layer_note").unwrap();
    *note = json!({"name": "laser_layer_note", "expression": "C02", "text": "C02", "unit": "text", "value": null});
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({})).unwrap());
    // The sheet's outline on T1, which LightBurn never cuts, not on C02, which it cuts at 100%.
    assert_eq!(lbrn.matches("<Shape Type=\"Rect\" CutIndex=\"30\"").count(), 1, "{lbrn}");
    assert!(!lbrn.contains("<Shape Type=\"Rect\" CutIndex=\"2\"") && lbrn.contains("<CutSetting type=\"Tool\">\n        <index Value=\"30\"/>"), "{lbrn}");
    // C02 keeps cutting, its output on.
    assert_eq!(lbrn.matches("<index Value=\"2\"/>").count(), 1, "{lbrn}");
    assert!(!lbrn.contains("doOutput"), "{lbrn}");
    assert!(h.logs.iter().any(|w| w.contains("notes on C02, the cut layer, where LightBurn would cut them: they went on T1")), "{:?}", h.logs);
}

#[test]
fn a_design_laid_out_on_sheets_is_cut_from_its_sheets_only() {
    let mut h = jig_and_gear(true);
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({})).unwrap());
    assert!(h.logs.is_empty(), "{:?}", h.logs);
    // One group, the sheet's: its outline on T1, then its parts' groups, the artwork's over the
    // jig's. Nothing where the parts were made: the gear's circle is on the sheet only.
    assert_eq!(lbrn.matches("<Shape Type=\"Group\">").count(), 4, "{lbrn}");
    assert!(lbrn.contains("</CutSetting>\n    <Shape Type=\"Group\">\n        <XForm>1 0 0 1 0 0</XForm>\n        <Children>\n            <Shape Type=\"Path\" CutIndex=\"30\""), "{lbrn}");
    assert_eq!(lbrn.matches("Rx=\"10\" Ry=\"10\">").count(), 1, "{lbrn}");
    assert!(lbrn.contains("Rx=\"10\" Ry=\"10\">\n                        <XForm>1 0 0 1 15 15</XForm>"), "{lbrn}");
    // The sheet in the file's corner, as in rows; the jig at (35, 5) on it, its first serial
    // (14, 15) in its frame) at (49, 20), on the artwork's layer.
    assert!(lbrn.contains("<VertList>V0 0c0x1c1x1V100 0c0x1c1x1V100 80c0x1c1x1V0 80c0x1c1x1</VertList>"), "{lbrn}");
    assert!(lbrn.contains("CutIndex=\"6\" VertID=\"13\" PrimID=\"13\">\n                        <XForm>1 0 0 1 0 0</XForm>\n                        <VertList>V49 20c0x1c1x1V55 20c0x1c1x1</VertList>"), "{lbrn}");
    // No rows sheet's outline: the layout sheet draws its own.
    assert!(!lbrn.contains("Type=\"Rect\""), "{lbrn}");
    assert!(lbrn.contains("Parts: Gear, Engrave jig 1x2, Engrave jig 1x2 artwork (on 1 layout sheet from OmiLaser's Layout, side by side from the origin, 20 mm apart, and not also where they were made)&#10;  Layout sheet 1: Gear, Engrave jig 1x2, Engrave jig 1x2 artwork&#10;"), "{lbrn}");
    // Where the design lays them: the sheet where it lies, at x = 200, and still nothing else.
    let mut h = jig_and_gear(true);
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({"placement": "design"})).unwrap());
    assert_eq!(lbrn.matches("<Shape Type=\"Group\">").count(), 4, "{lbrn}");
    assert!(lbrn.contains("Rx=\"10\" Ry=\"10\">\n                        <XForm>1 0 0 1 215 15</XForm>") && lbrn.matches("Rx=\"10\"").count() == 1, "{lbrn}");
    assert!(lbrn.contains("(on 1 layout sheet from OmiLaser's Layout, where the design lays them, and not also where they were made)"), "{lbrn}");
    // The SVG: the sheet a group of its parts' groups.
    let mut h = jig_and_gear(true);
    let svg = text(export::export(&mut h, "svg", &json!({})).unwrap());
    assert!(svg.contains("  <g id=\"sheet-1\">\n    <title>Layout sheet 1</title>\n    <g id=\"part-1\">\n      <title>Gear</title>"), "{svg}");
    assert_eq!(svg.matches("<g id=").count(), 4, "{svg}");
}

#[test]
fn parts_on_no_layout_sheet_go_in_rows_to_the_right_of_the_sheets() {
    let mut h = jig_and_gear(true);
    // A deck made after the layout: on no sheet.
    h.replies[0].1["sketches"].as_array_mut().unwrap().push(json!({"id": 20, "name": "Deck laser cut"}));
    h.replies[1].1["components"].as_array_mut().unwrap().push(json!({"id": 21, "name": "Deck", "sketches": ["Deck laser cut"], "occurrences": []}));
    h.sketches.push((20, json!({"name": "Deck laser cut", "status": "solved", "plane": plane(0.0), "curves": [{"type": "circle", "construction": false, "center_at": [0.0, 0.0], "radius": 4.0}]})));
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({"sheet_width": 50, "sheet_height": 50, "gap": 2})).unwrap());
    // Right of the 100 mm sheet and the 20 mm between sheets, 2 mm in: its centre at (126, 6).
    assert!(lbrn.contains("Rx=\"4\" Ry=\"4\">\n                <XForm>1 0 0 1 126 6</XForm>"), "{lbrn}");
    assert!(lbrn.contains("<Shape Type=\"Rect\" CutIndex=\"30\" W=\"50\" H=\"50\" Cr=\"0\">\n        <XForm>1 0 0 1 145 25</XForm>"), "{lbrn}");
    assert!(lbrn.contains("&#10;  On no layout sheet: Deck (in rows on 1 sheet of 50 × 50 mm, 2 mm apart, to the right of the layout sheets)&#10;"), "{lbrn}");
}

#[test]
fn a_jigs_artwork_is_on_its_own_layer_over_the_jig_its_output_off() {
    let mut h = jig_and_gear(false);
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({})).unwrap());
    assert!(h.logs.is_empty(), "{:?}", h.logs);
    // Score (the jig's crosshairs), cut, the artwork, T1 (the targets).
    let settings: Vec<&str> = lbrn.match_indices("<index Value=\"").map(|(i, _)| &lbrn[i + 14..i + 16]).collect();
    assert_eq!(settings, ["1\"", "2\"", "6\"", "30"], "{lbrn}");
    assert!(
        lbrn.contains("<index Value=\"6\"/>\n        <name Value=\"Jig artwork\"/>\n        <minPower Value=\"80\"/>\n        <maxPower Value=\"80\"/>\n        <speed Value=\"30\"/>\n        <priority Value=\"2\"/>\n        <doOutput Value=\"0\"/>"),
        "{lbrn}"
    );
    // The jig's crosshairs stay on the score layer; the artwork's two serials on C06, over the
    // jig in rows (the gear, 20 mm tall, beside it): its first at (3 + 14, 3 + 15).
    assert_eq!((lbrn.matches("CutIndex=\"1\"").count(), lbrn.matches("CutIndex=\"6\"").count()), (4, 2), "{lbrn}");
    assert!(lbrn.contains("<VertList>V17 18c0x1c1x1V23 18c0x1c1x1</VertList>"), "{lbrn}");
    assert!(lbrn.contains("C06 Jig artwork: 80% at 30 mm/s, output off: turn it on, and the jig's layers off, to engrave the parts in the cut jig"), "{lbrn}");
    // In the SVG, cyan, which LightBurn puts on C06.
    let mut h = jig_and_gear(false);
    let svg = text(export::export(&mut h, "svg", &json!({})).unwrap());
    assert_eq!(svg.matches("stroke=\"#00E0E0\"").count(), 1, "{svg}");
    assert!(svg.contains("Colours: cut #FF0000 (C02), score #0000FF (C01), engrave #000000 (C00) filled, the jig's artwork #00E0E0 (C06); notes left out"), "{svg}");
}

#[test]
fn what_cant_be_placed_is_told_in_the_file_and_the_log() {
    let mut h = deck_and_wheel();
    // A score sketch standing up in its part, roles written wrong, an open engraved contour.
    h.replies[0].1["sketches"].as_array_mut().unwrap().push(json!({"id": 11, "name": "Deck laser cut 3 passes"}));
    h.replies[0].1["sketches"].as_array_mut().unwrap().push(json!({"id": 13, "name": "Deck laser cut 2"}));
    h.replies[0].1["sketches"].as_array_mut().unwrap().push(json!({"id": 12, "name": "Wheel laser engrave"}));
    h.replies[1].1["components"][2]["sketches"].as_array_mut().unwrap().push(json!("Wheel laser engrave"));
    h.sketches.push((12, json!({"name": "Wheel laser engrave", "status": "solved", "plane": plane(3.0), "curves": [line([0.0, 0.0], [5.0, 5.0])]})));
    let lbrn = text(export::export(&mut h, "lbrn2", &json!({"sheet_width": 50, "sheet_height": 50})).unwrap());
    assert!(h.logs.iter().any(|w| w.contains("`Deck laser cut 3 passes` names a laser role, but passes need the power and speed")), "{:?}", h.logs);
    assert!(h.logs.iter().any(|w| w.contains("`Deck laser cut 2` names a laser role, but its name goes on after the role")), "{:?}", h.logs);
    assert!(h.logs.iter().any(|w| w.contains("`Wheel laser engrave` has an open contour, which can't be filled")), "{:?}", h.logs);
    // The deck (40 × 20) and the wheel (30 × 30) don't fit side by side on a 50 mm sheet.
    assert!(lbrn.contains("in rows on 2 sheets of 50 × 50 mm"), "{lbrn}");
    // The notes carry the warnings and show as the project opens.
    assert!(lbrn.contains("<Notes ShowOnLoad=\"1\"") && lbrn.contains("Warnings:&#10;  - "), "{lbrn}");
}

/// A design of `n` parts, each a 10 mm square cut, side by side, and `bad` sketches whose names
/// name a role wrongly, each a warning.
fn many_parts(n: usize, bad: usize) -> Canned {
    let mut h = deck_and_wheel();
    let identity = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let mut listed = Vec::new();
    let mut components = vec![json!({"id": 0, "name": "Many", "sketches": [], "occurrences": []})];
    h.sketches.clear();
    for k in 0..n {
        let (id, name) = (100 + 2 * k as u64, format!("Part {k} laser cut"));
        listed.push(json!({"id": id, "name": name, "status": "solved"}));
        let x = 12.0 * k as f64;
        let curves = vec![line([x, 0.0], [x + 10.0, 0.0]), line([x + 10.0, 0.0], [x + 10.0, 10.0]), line([x + 10.0, 10.0], [x, 10.0]), line([x, 10.0], [x, 0.0])];
        h.sketches.push((id, json!({"name": name, "status": "solved", "plane": plane(0.0), "curves": curves})));
        components.push(json!({"id": id + 1, "name": format!("Part {k}"), "sketches": [name], "occurrences": [{"id": 10_000 + k, "parent": 0, "transform": identity}]}));
    }
    for k in 0..bad {
        listed.push(json!({"id": 5000 + k, "name": format!("Bad {k} laser cut 3 passes"), "status": "solved"}));
    }
    for (c, r) in &mut h.replies {
        if c == "document.inspect" {
            *r = json!({"name": "Many", "sketches": listed});
        } else if c == "component.list" {
            *r = json!({"components": components});
        }
    }
    h
}

#[test]
fn an_export_stays_within_a_runs_256_host_calls_or_is_refused_before_reading() {
    use crate::read::{MOST_SKETCHES, OTHER_CALLS};
    assert!(MOST_SKETCHES + OTHER_CALLS <= 256, "{} + {}", MOST_SKETCHES, OTHER_CALLS);
    // The most sketches an export reads, with more warnings than it logs: within the budget,
    // progress reports and log lines counted.
    let mut h = many_parts(MOST_SKETCHES, 40);
    export::export(&mut h, "lbrn2", &json!({"placement": "design"})).unwrap();
    let total = h.calls.len() + h.reports + h.logs.len();
    assert!(total <= 256, "{total} host calls");
    assert_eq!(h.logs.len(), export::MOST_LOGS + 1);
    assert!(h.logs.last().unwrap().ends_with("more warnings: the file's notes list them all"), "{:?}", h.logs.last());
    // One more: refused, saying why, before any sketch is read.
    let mut h = many_parts(MOST_SKETCHES + 1, 0);
    match export::export(&mut h, "lbrn2", &json!({})) {
        Err(Failure::Unsupported(why)) => assert!(why.contains("201 laser sketches") && why.contains("256 host calls"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(!h.calls.iter().any(|c| c == "sketch.inspect"), "{:?}", h.calls);
}
