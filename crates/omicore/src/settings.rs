//! The numbers every Omi plugin shares through the design: the model scale and the printer
//! profile. They are design parameters (`omi_scale` and `print_*`), so every plugin reads the same
//! values, and a design without them takes the defaults: 1/10, and a Bambu Lab P2S with a 0.4 mm
//! nozzle. Plugins only read them; OmiPrint's `printer` command writes them.

use crate::{Failure, Host};
use serde_json::{json, Value};

/// The model scale, 1:`n`. Sizes are drawn at 1/10 and scaled by 10/`n`; fits, gaps, walls,
/// bridges and the overhang limit never scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub n: f64,
}

impl Scale {
    /// The scale every size is given at.
    pub const REFERENCE: f64 = 10.0;
    pub const DEFAULT: Scale = Scale { n: 10.0 };

    /// What a size at 1/10 is multiplied by at this scale.
    pub fn factor(self) -> f64 {
        Self::REFERENCE / self.n
    }

    /// A size given at 1/10, at this scale: rounded to `step` and kept at least `min`, the
    /// smallest size that still prints and works.
    pub fn size(self, at_tenth: f64, min: f64, step: f64) -> f64 {
        let x = (at_tenth * self.factor() / step).round() * step;
        // Round away the binary noise of the multiplication: 0.1 * 3 is 0.30000000000000004.
        let x = (x * 1e6).round() / 1e6;
        x.max(min)
    }
}

/// The printer profile: how the parts are printed, and the fits every part takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Printer {
    /// Nozzle diameter (mm).
    pub nozzle: f64,
    /// Layer height (mm).
    pub layer: f64,
    /// Extrusion line width (mm).
    pub line: f64,
    /// Build volume X, Y and Z (mm).
    pub bed: [f64; 3],
    /// Kept clear at each side of the bed (mm): a part must fit in the bed less twice this.
    pub margin: f64,
    /// What a printed hole comes out undersize, added to every hole's diameter (mm); 0 when the
    /// slicer compensates.
    pub hole_comp: f64,
    /// The steepest overhang that prints without support, from vertical (degrees).
    pub overhang: f64,
    /// The longest flat bridge (mm).
    pub bridge: f64,
    /// How far the first layers spread (mm); edges on the bed get a chamfer about twice this.
    pub elephant_foot: f64,
    /// Print-in-place gap between parts side by side (mm), and above one another (mm).
    pub gap: f64,
    pub gap_z: f64,
    /// Fit classes, on the diameter, on top of hole compensation (mm).
    pub fit_press: f64,
    pub fit_snug: f64,
    pub fit_sliding: f64,
    pub fit_loose: f64,
    /// The material the parts are printed in.
    pub material: String,
}

impl Default for Printer {
    /// A Bambu Lab P2S with its 0.4 mm nozzle (plan, revision 2 and section 4.4).
    fn default() -> Self {
        let (nozzle, layer) = (0.4, 0.2);
        let line = line_width(nozzle);
        Printer {
            nozzle,
            layer,
            line,
            bed: [256.0, 256.0, 256.0],
            margin: 3.0,
            hole_comp: 0.2,
            overhang: overhang_limit(line, layer),
            bridge: 5.0,
            elephant_foot: 0.2,
            gap: 0.3,
            gap_z: 2.0 * layer,
            fit_press: -0.05,
            fit_snug: 0.15,
            fit_sliding: 0.35,
            fit_loose: 0.55,
            material: "PETG".into(),
        }
    }
}

/// The line width a slicer uses for a nozzle: 1.05 × the nozzle, to the hundredth (0.42 for 0.4).
pub fn line_width(nozzle: f64) -> f64 {
    (nozzle * 1.05 * 100.0).round() / 100.0
}

/// The overhang limit, from vertical, by the rule that each layer rests on half the line below
/// it: arctan(0.5 · line / layer), kept between 35° and 75°, to a tenth of a degree. A 0.42 mm
/// line on 0.2 mm layers gives 46.4°.
pub fn overhang_limit(line: f64, layer: f64) -> f64 {
    ((0.5 * line / layer).atan().to_degrees().clamp(35.0, 75.0) * 10.0).round() / 10.0
}

impl Printer {
    /// The build volume a part must fit in: the bed less the margin at each side.
    pub fn usable(&self) -> [f64; 3] {
        [self.bed[0] - 2.0 * self.margin, self.bed[1] - 2.0 * self.margin, self.bed[2] - self.margin]
    }

    /// The thinnest wall that prints solid: two lines.
    pub fn min_wall(&self) -> f64 {
        2.0 * self.line
    }

    /// The thinnest feature (a tooth tip, a tread rib, a letter's stroke): one line.
    pub fn min_feature(&self) -> f64 {
        self.line
    }

    /// `z` raised to the next layer boundary, so a bridge or a step starts on a layer.
    pub fn snap_up(&self, z: f64) -> f64 {
        let k = (z / self.layer - 1e-9).ceil();
        (k * self.layer * 1e6).round() / 1e6
    }
}

/// The scale and the printer, and which of their parameters the design holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub scale: Scale,
    pub printer: Printer,
    /// The names of the parameters found in the design; the others took their defaults.
    pub found: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { scale: Scale::DEFAULT, printer: Printer::default(), found: Vec::new() }
    }
}

/// The parameter that holds the scale's `n`: 10 for 1/10.
pub const SCALE: &str = "omi_scale";

/// The printer's parameters, with their units.
const LENGTHS: [&str; 15] = [
    "print_nozzle",
    "print_layer",
    "print_line",
    "print_bed_x",
    "print_bed_y",
    "print_bed_z",
    "print_margin",
    "print_hole_comp",
    "print_bridge",
    "print_elephant_foot",
    "print_gap",
    "print_gap_z",
    "print_fit_press",
    "print_fit_snug",
    "print_fit_sliding",
];
const MORE_LENGTHS: [&str; 1] = ["print_fit_loose"];
const ANGLES: [&str; 1] = ["print_overhang"];
const TEXTS: [&str; 1] = ["print_material"];

/// The settings from `parameters.list`'s reply. A parameter that is missing, or whose value is
/// not a usable number, keeps its default; values out of any sensible range are refused, since a
/// typo there would quietly spoil every part.
pub fn from_parameters(reply: &Value) -> Result<Settings, Failure> {
    let mut s = Settings::default();
    let params = reply.get("parameters").and_then(Value::as_array).cloned().unwrap_or_default();
    let find = |name: &str| params.iter().find(|p| p.get("name").and_then(Value::as_str) == Some(name));
    let number = |name: &'static str, lo: f64, hi: f64| -> Result<Option<f64>, Failure> {
        let Some(p) = find(name) else { return Ok(None) };
        let v = p.get("value").and_then(Value::as_f64).ok_or_else(|| Failure::Input(name, "is not a number".into()))?;
        if !(lo..=hi).contains(&v) {
            return Err(Failure::Input(name, format!("is {v}; it must be from {lo} to {hi}")));
        }
        Ok(Some(v))
    };
    if let Some(n) = number(SCALE, 1.0, 100.0)? {
        s.scale = Scale { n };
        s.found.push(SCALE.into());
    }
    let p = &mut s.printer;
    let set = |name: &'static str, lo: f64, hi: f64, slot: &mut f64| -> Result<bool, Failure> {
        Ok(number(name, lo, hi)?.map(|v| *slot = v).is_some())
    };
    let mut found = Vec::new();
    let [bed_x, bed_y, bed_z] = &mut p.bed;
    for (name, lo, hi, slot) in [
        ("print_nozzle", 0.1, 2.0, &mut p.nozzle),
        ("print_layer", 0.02, 1.2, &mut p.layer),
        ("print_line", 0.1, 2.5, &mut p.line),
        ("print_bed_x", 20.0, 2000.0, bed_x),
        ("print_bed_y", 20.0, 2000.0, bed_y),
        ("print_bed_z", 20.0, 2000.0, bed_z),
        ("print_margin", 0.0, 50.0, &mut p.margin),
        ("print_hole_comp", 0.0, 1.0, &mut p.hole_comp),
        ("print_overhang", 20.0, 80.0, &mut p.overhang),
        ("print_bridge", 0.0, 100.0, &mut p.bridge),
        ("print_elephant_foot", 0.0, 2.0, &mut p.elephant_foot),
        ("print_gap", 0.05, 2.0, &mut p.gap),
        ("print_gap_z", 0.02, 4.0, &mut p.gap_z),
        ("print_fit_press", -1.0, 1.0, &mut p.fit_press),
        ("print_fit_snug", -1.0, 1.0, &mut p.fit_snug),
        ("print_fit_sliding", -1.0, 2.0, &mut p.fit_sliding),
        ("print_fit_loose", -1.0, 3.0, &mut p.fit_loose),
    ] {
        if set(name, lo, hi, slot)? {
            found.push(name.to_string());
        }
    }
    // A nozzle or layer set without its line width or overhang derives them, as the defaults do.
    let given = |n: &str| found.iter().any(|f| f == n);
    if !given("print_line") && (given("print_nozzle") || given("print_layer")) {
        p.line = line_width(p.nozzle);
    }
    if !given("print_overhang") && (given("print_nozzle") || given("print_layer") || given("print_line")) {
        p.overhang = overhang_limit(p.line, p.layer);
    }
    if !given("print_gap_z") && given("print_layer") {
        p.gap_z = 2.0 * p.layer;
    }
    if let Some(m) = find("print_material") {
        let text = m.get("expression").and_then(Value::as_str).unwrap_or("").trim().trim_matches('"').trim();
        if !text.is_empty() {
            p.material = text.to_string();
            found.push("print_material".into());
        }
    }
    s.found.extend(found);
    Ok(s)
}

/// The design's settings: one `parameters.list`. Plugins that read them list that command in
/// their manifest.
pub fn read(h: &mut impl Host) -> Result<Settings, Failure> {
    from_parameters(&h.run("parameters.list", json!({"filter": "user"}))?)
}

/// Writes `s` into the design. A parameter the design lacks (`current.found` doesn't name it) is
/// added with `parameters.add`; the ones it has change together in one `parameters.change`, unless
/// `only_missing`, which leaves them as they are. Plugins that write the settings list both
/// commands in their manifest.
pub fn write(h: &mut impl Host, s: &Settings, current: &Settings, only_missing: bool) -> Result<(), Failure> {
    let mut changes = serde_json::Map::new();
    for (name, expression, unit, comment) in parameters(s) {
        // A length or an angle carries its unit, so the design's own units don't change it.
        let expression = match unit {
            "mm" | "deg" => format!("{expression} {unit}"),
            _ => expression,
        };
        if current.found.iter().any(|f| f == name) {
            if !only_missing {
                changes.insert(name.into(), json!(expression));
            }
        } else {
            h.run("parameters.add", json!({"name": name, "expression": expression, "unit": unit, "comment": comment}))?;
        }
    }
    if !changes.is_empty() {
        h.run("parameters.change", json!({"changes": changes}))?;
    }
    Ok(())
}

/// Every setting as the parameter that holds it: (name, expression, unit, comment).
pub fn parameters(s: &Settings) -> Vec<(&'static str, String, &'static str, &'static str)> {
    let p = &s.printer;
    let num = |v: f64| format!("{}", (v * 1e6).round() / 1e6);
    let mut out = vec![(SCALE, num(s.scale.n), "", "Omi plugins: the model scale is 1:omi_scale")];
    for (name, value, comment) in [
        ("print_nozzle", p.nozzle, "Nozzle diameter"),
        ("print_layer", p.layer, "Layer height"),
        ("print_line", p.line, "Line width"),
        ("print_bed_x", p.bed[0], "Build volume X"),
        ("print_bed_y", p.bed[1], "Build volume Y"),
        ("print_bed_z", p.bed[2], "Build volume Z"),
        ("print_margin", p.margin, "Kept clear at each side of the bed"),
        ("print_hole_comp", p.hole_comp, "Added to every printed hole's diameter"),
        ("print_bridge", p.bridge, "Longest flat bridge"),
        ("print_elephant_foot", p.elephant_foot, "First-layer spread"),
        ("print_gap", p.gap, "Print-in-place gap, side by side"),
        ("print_gap_z", p.gap_z, "Print-in-place gap, one above the other"),
        ("print_fit_press", p.fit_press, "Press fit, on the diameter"),
        ("print_fit_snug", p.fit_snug, "Snug fit, on the diameter"),
        ("print_fit_sliding", p.fit_sliding, "Sliding fit, on the diameter"),
        ("print_fit_loose", p.fit_loose, "Loose fit, on the diameter"),
    ] {
        out.push((name, num(value), "mm", comment));
    }
    out.push(("print_overhang", num(p.overhang), "deg", "Steepest overhang without support, from vertical"));
    out.push(("print_material", p.material.clone(), "text", "Material the parts are printed in"));
    debug_assert_eq!(out.len(), 1 + LENGTHS.len() + MORE_LENGTHS.len() + ANGLES.len() + TEXTS.len());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_follow_the_scale_with_their_minimums() {
        // The visual plan's scale table: wheel Ø 85 at 1/10, at least 20, to the millimetre.
        let wheel = |n: f64| Scale { n }.size(85.0, 20.0, 1.0);
        assert_eq!([8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0].map(wheel), [106.0, 85.0, 71.0, 53.0, 47.0, 35.0, 30.0]);
        // A hex hub of 12 at 1/10 never drops below 4, in half millimetres.
        assert_eq!(Scale { n: 28.0 }.size(12.0, 4.0, 0.5), 4.5);
        assert_eq!(Scale { n: 8.0 }.size(12.0, 4.0, 0.5), 15.0);
        // A drive module of 1 at 1/10 in steps of 0.05, at least 0.8.
        assert_eq!(Scale { n: 24.0 }.size(1.0, 0.8, 0.05), 0.8);
        assert_eq!(Scale { n: 8.0 }.size(1.0, 0.8, 0.05), 1.25);
    }

    #[test]
    fn the_p2s_profile_derives_its_line_and_overhang() {
        let p = Printer::default();
        assert_eq!((p.line, p.gap_z), (0.42, 0.4));
        assert_eq!(p.overhang, 46.4);
        assert_eq!(p.usable(), [250.0, 250.0, 253.0]);
        assert_eq!((p.min_wall(), p.min_feature()), (0.84, 0.42));
        assert_eq!((p.snap_up(2.7), p.snap_up(2.8), p.snap_up(0.0)), (2.8, 2.8, 0.0));
        // A 0.6 mm nozzle on 0.3 mm layers.
        assert_eq!(line_width(0.6), 0.63);
        assert_eq!(overhang_limit(0.63, 0.3), 46.4);
        // Kept between 35° and 75°.
        assert_eq!(overhang_limit(0.1, 1.0), 35.0);
        assert_eq!(overhang_limit(2.0, 0.1), 75.0);
    }

    fn reply(params: &[(&str, Value)]) -> Value {
        json!({"parameters": params.iter().map(|(n, v)| {
            if v.is_string() { json!({"name": n, "expression": v}) } else { json!({"name": n, "value": v}) }
        }).collect::<Vec<_>>()})
    }

    #[test]
    fn a_design_without_parameters_takes_the_defaults() {
        assert_eq!(from_parameters(&json!({"parameters": []})).unwrap(), Settings::default());
        assert_eq!(from_parameters(&json!({})).unwrap(), Settings::default());
    }

    #[test]
    fn parameters_override_the_defaults_and_derive_the_rest() {
        let s = from_parameters(&reply(&[
            ("omi_scale", json!(16)),
            ("print_nozzle", json!(0.6)),
            ("print_layer", json!(0.3)),
            ("print_material", json!("\"ASA\"")),
            ("unrelated", json!(5)),
        ]))
        .unwrap();
        assert_eq!(s.scale, Scale { n: 16.0 });
        assert_eq!((s.printer.nozzle, s.printer.layer, s.printer.line), (0.6, 0.3, 0.63));
        assert_eq!(s.printer.overhang, 46.4);
        assert_eq!(s.printer.gap_z, 0.6);
        assert_eq!(s.printer.material, "ASA");
        assert_eq!(s.found, ["omi_scale", "print_nozzle", "print_layer", "print_material"]);
        // A set overhang wins over the derived one.
        let s = from_parameters(&reply(&[("print_layer", json!(0.12)), ("print_overhang", json!(45))])).unwrap();
        assert_eq!(s.printer.overhang, 45.0);
    }

    #[test]
    fn values_out_of_range_are_refused_with_their_parameter() {
        for (name, v) in [("omi_scale", json!(0)), ("print_layer", json!(5)), ("print_nozzle", json!("x"))] {
            match from_parameters(&reply(&[(name, v.clone())])) {
                Err(Failure::Input(f, _)) => assert_eq!(f, name),
                other => panic!("{name} = {v}: {other:?}"),
            }
        }
    }

    /// A host that records the commands it is sent.
    #[derive(Default)]
    struct Log(Vec<(String, Value)>);
    impl Host for Log {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            self.0.push((command.into(), args));
            Ok(Value::Null)
        }
        fn progress(&mut self, _: f32, _: &str) {}
        fn cancelled(&mut self) -> bool {
            false
        }
        fn open_form(&mut self, _: &str, _: &Value) -> Result<(), Failure> {
            Ok(())
        }
    }

    #[test]
    fn writing_adds_what_is_missing_and_changes_the_rest_at_once() {
        let mut current = Settings::default();
        current.found = vec!["omi_scale".into(), "print_layer".into()];
        let mut wanted = Settings::default();
        wanted.scale = Scale { n: 16.0 };
        wanted.printer.layer = 0.16;
        let mut h = Log::default();
        write(&mut h, &wanted, &current, false).unwrap();
        let adds: Vec<&Value> = h.0.iter().filter(|(c, _)| c == "parameters.add").map(|(_, a)| a).collect();
        let changes: Vec<&Value> = h.0.iter().filter(|(c, _)| c == "parameters.change").map(|(_, a)| a).collect();
        assert_eq!(adds.len(), parameters(&wanted).len() - 2);
        assert_eq!(changes, [&json!({"changes": {"omi_scale": "16", "print_layer": "0.16 mm"}})]);
        let nozzle = adds.iter().find(|a| a["name"] == "print_nozzle").unwrap();
        assert_eq!((&nozzle["expression"], &nozzle["unit"]), (&json!("0.4 mm"), &json!("mm")));
        let material = adds.iter().find(|a| a["name"] == "print_material").unwrap();
        assert_eq!((&material["expression"], &material["unit"]), (&json!("PETG"), &json!("text")));
        // Only the missing ones: no change.
        let mut h = Log::default();
        write(&mut h, &wanted, &current, true).unwrap();
        assert!(h.0.iter().all(|(c, _)| c == "parameters.add"));
    }

    #[test]
    fn every_setting_has_a_parameter_that_reads_back() {
        let mut s = Settings::default();
        s.scale = Scale { n: 24.0 };
        s.printer.hole_comp = 0.15;
        s.printer.material = "PLA".into();
        let params = parameters(&s);
        let back = json!({"parameters": params.iter().map(|(n, e, unit, _)| {
            if *unit == "text" { json!({"name": n, "expression": e}) } else { json!({"name": n, "value": e.parse::<f64>().unwrap()}) }
        }).collect::<Vec<_>>()});
        let read = from_parameters(&back).unwrap();
        assert_eq!((read.scale, read.printer), (s.scale, s.printer));
    }
}
