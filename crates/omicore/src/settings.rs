//! The numbers every Omi plugin shares through the design: the model scale and the printer
//! profile. They are design parameters (`omi_scale` and `print_*`), so every plugin reads the same
//! values, and a design without them takes the defaults: 1/10, and a Bambu Lab P2S with a 0.4 mm
//! nozzle. Plugins only read them; OmiPrint's `printer` command writes them.

use crate::hardware::Material;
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
    /// smallest size that still prints and works. A `step` that is not a positive number leaves
    /// the size unrounded, and a size that comes out infinite or not a number is `min`.
    pub fn size(self, at_tenth: f64, min: f64, step: f64) -> f64 {
        let x = at_tenth * self.factor();
        if !x.is_finite() {
            return min;
        }
        if !(step > 0.0 && step.is_finite()) {
            return x.max(min);
        }
        let x = (x / step).round() * step;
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
    /// Layer height (mm), at most 0.8 × the nozzle.
    pub layer: f64,
    /// Extrusion line width (mm), 0.8 to 2 × the nozzle.
    pub line: f64,
    /// Build volume X, Y and Z (mm).
    pub bed: [f64; 3],
    /// Kept clear at each side of the bed (mm): a part must fit in the bed less twice this, so it
    /// is less than half the bed across and less than its height.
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
        let nozzle = 0.4;
        let layer = default_layer(nozzle);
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

/// The line width a slicer uses for a nozzle: 1.05 × the nozzle (0.42 for 0.4).
pub fn line_width(nozzle: f64) -> f64 {
    1.05 * nozzle
}

/// The overhang limit, from vertical, by the rule that each layer rests on half the line below
/// it: arctan(0.5 · line / layer), kept between 35° and 75°, in degrees. A 0.42 mm line on 0.2 mm
/// layers gives 46.4°.
pub fn overhang_limit(line: f64, layer: f64) -> f64 {
    (0.5 * line / layer).atan().to_degrees().clamp(35.0, 75.0)
}

/// The layer height a profile takes when it sets none, or a bad one: 0.2 mm, or half the nozzle
/// when that is less, so it suits a fine nozzle too.
fn default_layer(nozzle: f64) -> f64 {
    (nozzle / 2.0).min(0.2)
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
        crate::kit::snap_up(z, self.layer)
    }

    /// The material as the hardware tables know it ([`Material::from_name`]): `None` for one they
    /// don't, such as TPU.
    pub fn material_kind(&self) -> Option<Material> {
        Material::from_name(&self.material)
    }
}

/// The scale and the printer, and which of their parameters the design holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub scale: Scale,
    pub printer: Printer,
    /// The names of the parameters the design holds, usable or not; the others took their
    /// defaults.
    pub found: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { scale: Scale::DEFAULT, printer: Printer::default(), found: Vec::new() }
    }
}

/// The parameter that holds the scale's `n`: 10 for 1/10.
pub const SCALE: &str = "omi_scale";

/// The rule that derives the line width from the nozzle ([`line_width`]), as SolidCraft reads it.
const LINE_RULE: &str = "1.05 * print_nozzle";
/// The rule that derives the gap above from the layer: two layers.
const GAP_Z_RULE: &str = "2 * print_layer";
/// The rule that derives the overhang limit from the line and the layer ([`overhang_limit`]).
/// SolidCraft's `atan` gives an angle, which its `min` and `max` compare with degrees.
const OVERHANG_RULE: &str = "max(35 deg, min(75 deg, atan(0.5 * print_line / print_layer)))";

/// Whether `value` is `derived`, what its rule gives, but for the last digits: SolidCraft works a
/// rule out in its own order, and its replies keep 12 significant digits.
fn derives(value: f64, derived: f64) -> bool {
    (value - derived).abs() <= 1e-9 * derived.abs().max(1.0)
}

/// The settings from `parameters.list`'s reply, and the parameters they could not use, each with
/// why. A parameter the design lacks takes its default, and so does a bad one: a value that is not
/// a number or lies out of its range, a layer above 0.8 × the nozzle, a line width outside 0.8 to
/// 2 × the nozzle, a margin that leaves no room on the bed (half its width or depth, or all its
/// height), or an empty material. The line width, the overhang limit and the gap above default to
/// what their rules derive from the nozzle and the layer ([`line_width`], [`overhang_limit`] and
/// two layers), and the layer to 0.2 mm, or half the nozzle when that is less. OmiPrint's
/// `printer` command repairs a design with it.
pub fn parse(reply: &Value) -> (Settings, Vec<(&'static str, String)>) {
    let params = reply.get("parameters").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let find = |name: &str| params.iter().find(|p| p.get("name").and_then(Value::as_str) == Some(name));
    let mut s = Settings::default();
    let mut bad: Vec<(&'static str, String)> = Vec::new();
    // The names the design holds, and those of them whose numbers are usable.
    let (mut found, mut good): (Vec<String>, Vec<&str>) = (Vec::new(), Vec::new());
    let mut number = |name: &'static str, lo: f64, hi: f64, slot: &mut f64| {
        let Some(p) = find(name) else { return };
        found.push(name.into());
        match p.get("value").and_then(Value::as_f64) {
            Some(v) if (lo..=hi).contains(&v) => {
                *slot = v;
                good.push(name);
            }
            Some(v) => bad.push((name, format!("is {v}; it must be from {lo} to {hi}"))),
            None => {
                let why = p.get("error").and_then(Value::as_str).map_or("is not a number".into(), |e| format!("is not a number: {e}"));
                bad.push((name, why));
            }
        }
    };
    number(SCALE, 1.0, 100.0, &mut s.scale.n);
    let p = &mut s.printer;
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
        number(name, lo, hi, slot);
    }
    let given = |name: &str| good.contains(&name);
    // The layer and the line must suit the nozzle; what derives from them follows them.
    if !given("print_layer") {
        p.layer = default_layer(p.nozzle);
    } else if p.layer > 0.8 * p.nozzle + 1e-9 {
        bad.push(("print_layer", format!("is {} mm, more than 0.8 × the {} mm nozzle", p.layer, p.nozzle)));
        p.layer = default_layer(p.nozzle);
    }
    if !given("print_line") {
        p.line = line_width(p.nozzle);
    } else if !(0.8 * p.nozzle - 1e-9..=2.0 * p.nozzle + 1e-9).contains(&p.line) {
        bad.push(("print_line", format!("is {} mm; it must be from 0.8 to 2 × the {} mm nozzle", p.line, p.nozzle)));
        p.line = line_width(p.nozzle);
    }
    if !given("print_overhang") {
        p.overhang = overhang_limit(p.line, p.layer);
    }
    if !given("print_gap_z") {
        p.gap_z = 2.0 * p.layer;
    }
    if 2.0 * p.margin >= p.bed[0].min(p.bed[1]) || p.margin >= p.bed[2] {
        let [x, y, z] = p.bed;
        bad.push(("print_margin", format!("is {} mm, which leaves no room on a {x} × {y} × {z} mm bed", p.margin)));
        p.margin = Printer::default().margin;
    }
    if let Some(m) = find("print_material") {
        found.push("print_material".into());
        // A text parameter's text; SolidCraft gives it unquoted, its expression may be quoted.
        let text = m.get("text").or_else(|| m.get("expression")).and_then(Value::as_str).unwrap_or("");
        let text = text.trim().trim_matches('"').trim();
        if text.is_empty() {
            bad.push(("print_material", "is empty".into()));
        } else {
            p.material = text.to_string();
        }
    }
    s.found = found;
    (s, bad)
}

/// The settings from `parameters.list`'s reply, refusing any bad parameter ([`parse`] says what
/// is bad), since a typo there would quietly spoil every part. A parameter the design lacks takes
/// its default.
pub fn from_parameters(reply: &Value) -> Result<Settings, Failure> {
    let (s, bad) = parse(reply);
    match bad.into_iter().next() {
        Some((name, why)) => Err(Failure::Input(name, why)),
        None => Ok(s),
    }
}

/// The design's settings: one `parameters.list`. Plugins that read them list that command in
/// their manifest.
pub fn read(h: &mut impl Host) -> Result<Settings, Failure> {
    from_parameters(&h.run("parameters.list", json!({"filter": "user"}))?)
}

/// Writes `s` into the design, as [`parameters`] gives it. A parameter the design lacks
/// (`current.found` doesn't name it) is added with `parameters.add`, in that order, so a rule's
/// parameters are there before it; the ones it has change together in one `parameters.change`,
/// unless `only_missing`, which leaves them as they are. Plugins that write the settings list both
/// commands in their manifest.
pub fn write(h: &mut impl Host, s: &Settings, current: &Settings, only_missing: bool) -> Result<(), Failure> {
    let mut changes = serde_json::Map::new();
    for (name, expression, unit, comment) in parameters(s) {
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

/// Every setting as the parameter that holds it: (name, expression, unit, comment), each rule
/// after the parameters it reads. A length or an angle carries its unit, so the design's own
/// units don't change it (`0.4 mm`). The line width, the overhang limit and the gap above are
/// their rules (`2 * print_layer`) while they are what the rules give, so they go on following
/// the nozzle and the layer; one set apart from its rule is a number. The material is its text.
pub fn parameters(s: &Settings) -> Vec<(&'static str, String, &'static str, &'static str)> {
    let p = &s.printer;
    let num = |v: f64| format!("{}", (v * 1e6).round() / 1e6);
    let held = |v: f64, unit: &str, rule: Option<(&str, f64)>| match rule {
        Some((rule, derived)) if derives(v, derived) => rule.to_string(),
        _ => format!("{} {unit}", num(v)),
    };
    let mut out = vec![(SCALE, num(s.scale.n), "", "Omi plugins: the model scale is 1:omi_scale")];
    for (name, value, rule, comment) in [
        ("print_nozzle", p.nozzle, None, "Nozzle diameter"),
        ("print_layer", p.layer, None, "Layer height"),
        ("print_line", p.line, Some((LINE_RULE, line_width(p.nozzle))), "Line width"),
        ("print_bed_x", p.bed[0], None, "Build volume X"),
        ("print_bed_y", p.bed[1], None, "Build volume Y"),
        ("print_bed_z", p.bed[2], None, "Build volume Z"),
        ("print_margin", p.margin, None, "Kept clear at each side of the bed"),
        ("print_hole_comp", p.hole_comp, None, "Added to every printed hole's diameter"),
        ("print_bridge", p.bridge, None, "Longest flat bridge"),
        ("print_elephant_foot", p.elephant_foot, None, "First-layer spread"),
        ("print_gap", p.gap, None, "Print-in-place gap, side by side"),
        ("print_gap_z", p.gap_z, Some((GAP_Z_RULE, 2.0 * p.layer)), "Print-in-place gap, one above the other"),
        ("print_fit_press", p.fit_press, None, "Press fit, on the diameter"),
        ("print_fit_snug", p.fit_snug, None, "Snug fit, on the diameter"),
        ("print_fit_sliding", p.fit_sliding, None, "Sliding fit, on the diameter"),
        ("print_fit_loose", p.fit_loose, None, "Loose fit, on the diameter"),
    ] {
        out.push((name, held(value, "mm", rule), "mm", comment));
    }
    let overhang = Some((OVERHANG_RULE, overhang_limit(p.line, p.layer)));
    out.push(("print_overhang", held(p.overhang, "deg", overhang), "deg", "Steepest overhang without support, from vertical"));
    out.push(("print_material", p.material.clone(), "text", "Material the parts are printed in"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `a` is `b` to within a millionth of a millimetre or a degree.
    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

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
    fn a_size_without_a_step_is_not_rounded_and_one_without_a_size_is_its_minimum() {
        // A step that is not a positive number leaves the size as the scale makes it: 12 at 1/16
        // is 7.5, 7.4 at 1/10 stays 7.4.
        for step in [0.0, -0.3, f64::NAN, f64::INFINITY] {
            assert_eq!(Scale { n: 16.0 }.size(12.0, 4.0, step), 7.5, "{step}");
            assert_eq!(Scale { n: 10.0 }.size(7.4, 0.0, step), 7.4, "{step}");
            assert_eq!(Scale { n: 28.0 }.size(12.0, 5.0, step), 5.0, "{step}");
        }
        // A size that comes out infinite or not a number is the minimum.
        assert_eq!(Scale { n: 10.0 }.size(f64::INFINITY, 4.0, 0.5), 4.0);
        assert_eq!(Scale { n: 10.0 }.size(f64::NAN, 4.0, 0.5), 4.0);
        assert_eq!(Scale { n: 0.0 }.size(12.0, 4.0, 0.5), 4.0);
    }

    #[test]
    fn the_p2s_profile_derives_its_line_and_overhang() {
        let p = Printer::default();
        assert!(near(p.line, 0.42) && near(p.gap_z, 0.4), "{p:?}");
        assert_eq!((p.line, p.layer), (line_width(0.4), 0.2));
        // arctan(0.5 · 0.42 / 0.2) = arctan(1.05): 46.4°.
        assert!(near(p.overhang, 1.05f64.atan().to_degrees()) && (p.overhang - 46.4).abs() < 0.01);
        assert_eq!(p.usable(), [250.0, 250.0, 253.0]);
        assert!(near(p.min_wall(), 0.84) && near(p.min_feature(), 0.42));
        assert_eq!((p.snap_up(2.7), p.snap_up(2.8), p.snap_up(0.0)), (2.8, 2.8, 0.0));
        // A 0.6 mm nozzle on 0.3 mm layers: the same ratio, the same limit.
        assert!(near(line_width(0.6), 0.63));
        assert!(near(overhang_limit(0.63, 0.3), p.overhang));
        // Kept between 35° and 75°.
        assert_eq!(overhang_limit(0.1, 1.0), 35.0);
        assert_eq!(overhang_limit(2.0, 0.1), 75.0);
        assert_eq!(p.material_kind(), Some(Material::Petg));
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
        assert_eq!((s.printer.nozzle, s.printer.layer, s.printer.line), (0.6, 0.3, line_width(0.6)));
        assert_eq!(s.printer.overhang, overhang_limit(line_width(0.6), 0.3));
        assert_eq!(s.printer.gap_z, 0.6);
        assert_eq!(s.printer.material, "ASA");
        assert_eq!(s.printer.material_kind(), Some(Material::Asa));
        assert_eq!(s.found, ["omi_scale", "print_nozzle", "print_layer", "print_material"]);
        // A set overhang wins over the derived one.
        let s = from_parameters(&reply(&[("print_layer", json!(0.12)), ("print_overhang", json!(45))])).unwrap();
        assert_eq!(s.printer.overhang, 45.0);
        // A fine nozzle without a layer takes half its diameter, not a layer too thick for it.
        let s = from_parameters(&reply(&[("print_nozzle", json!(0.2))])).unwrap();
        assert_eq!((s.printer.layer, s.printer.gap_z), (0.1, 0.2));
        // A material the hardware tables don't know is kept, as text.
        let s = from_parameters(&reply(&[("print_material", json!("TPU 95A"))])).unwrap();
        assert_eq!((s.printer.material.as_str(), s.printer.material_kind()), ("TPU 95A", None));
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

    #[test]
    fn values_that_dont_suit_the_rest_of_the_printer_are_refused() {
        for (params, name) in [
            // A margin of half the bed or more leaves no room, across or up.
            (vec![("print_margin", json!(10)), ("print_bed_x", json!(20))], "print_margin"),
            (vec![("print_margin", json!(30)), ("print_bed_y", json!(60))], "print_margin"),
            (vec![("print_margin", json!(25)), ("print_bed_z", json!(25))], "print_margin"),
            // A layer above 0.8 × the nozzle.
            (vec![("print_layer", json!(0.33))], "print_layer"),
            (vec![("print_nozzle", json!(0.2)), ("print_layer", json!(0.2))], "print_layer"),
            // A line width outside 0.8 to 2 × the nozzle.
            (vec![("print_line", json!(0.3))], "print_line"),
            (vec![("print_line", json!(0.81))], "print_line"),
            (vec![("print_nozzle", json!(1.0)), ("print_line", json!(0.79))], "print_line"),
        ] {
            match from_parameters(&reply(&params)) {
                Err(Failure::Input(f, why)) => assert_eq!(f, name, "{why}"),
                other => panic!("{params:?}: {other:?}"),
            }
        }
        // At the limits they are taken.
        let s = from_parameters(&reply(&[("print_margin", json!(9.99)), ("print_bed_x", json!(20)), ("print_layer", json!(0.32)), ("print_line", json!(0.8))])).unwrap();
        assert_eq!((s.printer.margin, s.printer.layer, s.printer.line), (9.99, 0.32, 0.8));
        assert!(from_parameters(&reply(&[("print_line", json!(0.32))])).is_ok());
    }

    #[test]
    fn parsing_lists_what_it_could_not_use_and_keeps_the_defaults_for_it() {
        let (s, bad) = parse(&reply(&[
            ("omi_scale", json!(12)),
            ("print_nozzle", json!(0.6)),
            ("print_layer", json!(0.5)),
            ("print_line", json!(2.0)),
            ("print_bed_x", json!(30)),
            ("print_margin", json!(20)),
            ("print_gap", json!("oops")),
            ("print_hole_comp", json!(0.15)),
            ("print_material", json!("")),
        ]));
        let names: Vec<&str> = bad.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, ["print_gap", "print_layer", "print_line", "print_margin", "print_material"], "{bad:?}");
        // The good ones are used...
        let p = &s.printer;
        assert_eq!((s.scale.n, p.nozzle, p.bed[0], p.hole_comp), (12.0, 0.6, 30.0, 0.15));
        // ...the bad ones keep their defaults, the layer's and the line's suiting the nozzle, and
        // what derives from them follows.
        let d = Printer::default();
        assert_eq!((p.gap, p.margin, p.material.as_str()), (d.gap, d.margin, d.material.as_str()));
        assert_eq!((p.layer, p.line), (0.2, line_width(0.6)));
        assert_eq!((p.overhang, p.gap_z), (overhang_limit(line_width(0.6), 0.2), 0.4));
        // Every parameter the design holds is found, bad or not, so writing changes it.
        assert_eq!(s.found.len(), 9);
        // Strictly, the first is refused.
        assert!(matches!(from_parameters(&reply(&[("print_gap", json!("oops")), ("print_layer", json!(0.5))])), Err(Failure::Input("print_gap", _))));
        // SolidCraft's reason is kept when it gives one.
        let (_, bad) = parse(&json!({"parameters": [{"name": "print_line", "value": null, "error": "unknown parameter `nozzle`"}]}));
        assert_eq!(bad, [("print_line", "is not a number: unknown parameter `nozzle`".to_string())]);
    }

    /// The value of an expression as SolidCraft works it out, for the ones [`write`] sends:
    /// numbers, with `mm` or `deg` after them, parameter names, `*`, `/`, `+` and `-`, and `min`,
    /// `max` and `atan`. Lengths are in mm and angles in degrees, as `parameters.list` gives them.
    fn eval(e: &str, name: &dyn Fn(&str) -> f64) -> f64 {
        let mut tokens: Vec<String> = Vec::new();
        let mut chars = e.chars().peekable();
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() {
                chars.next();
            } else if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
                let mut word = String::new();
                while let Some(&c) = chars.peek().filter(|c| c.is_ascii_alphanumeric() || **c == '.' || **c == '_') {
                    word.push(c);
                    chars.next();
                }
                tokens.push(word);
            } else {
                tokens.push(c.to_string());
                chars.next();
            }
        }
        fn sum(t: &[String], at: &mut usize, name: &dyn Fn(&str) -> f64) -> f64 {
            let mut v = product(t, at, name);
            while let Some(op @ ("+" | "-")) = t.get(*at).map(String::as_str) {
                *at += 1;
                let w = product(t, at, name);
                v = if op == "+" { v + w } else { v - w };
            }
            v
        }
        fn product(t: &[String], at: &mut usize, name: &dyn Fn(&str) -> f64) -> f64 {
            let mut v = atom(t, at, name);
            while let Some(op @ ("*" | "/")) = t.get(*at).map(String::as_str) {
                *at += 1;
                let w = atom(t, at, name);
                v = if op == "*" { v * w } else { v / w };
            }
            v
        }
        fn atom(t: &[String], at: &mut usize, name: &dyn Fn(&str) -> f64) -> f64 {
            let token = t[*at].as_str();
            *at += 1;
            if let Ok(v) = token.parse::<f64>() {
                if matches!(t.get(*at).map(String::as_str), Some("mm" | "deg")) {
                    *at += 1;
                }
                return v;
            }
            if token == "-" {
                return -atom(t, at, name);
            }
            if token == "(" {
                let v = sum(t, at, name);
                assert_eq!(t[*at], ")");
                *at += 1;
                return v;
            }
            if t.get(*at).map(String::as_str) != Some("(") {
                return name(token);
            }
            *at += 1;
            let mut args = vec![sum(t, at, name)];
            while t[*at] == "," {
                *at += 1;
                args.push(sum(t, at, name));
            }
            assert_eq!(t[*at], ")");
            *at += 1;
            match token {
                "min" => args.into_iter().fold(f64::INFINITY, f64::min),
                "max" => args.into_iter().fold(f64::NEG_INFINITY, f64::max),
                "atan" => args[0].atan().to_degrees(),
                f => panic!("no function {f}"),
            }
        }
        let mut at = 0;
        let v = sum(&tokens, &mut at, name);
        assert_eq!(at, tokens.len(), "{e}");
        v
    }

    /// A design's user parameters, (name, expression, unit), as SolidCraft keeps them for the
    /// commands [`write`] and [`read`] send. Every expression is worked out as it is set, so one
    /// that reads a parameter the design lacks fails as it would there.
    #[derive(Default)]
    struct Design(Vec<(String, String, String)>);

    impl Design {
        fn value(&self, name: &str) -> f64 {
            let Some((_, e, _)) = self.0.iter().find(|(n, _, _)| n == name) else { panic!("the design has no {name}") };
            eval(e, &|n| self.value(n))
        }
        fn check(&self) {
            for (name, _, unit) in &self.0 {
                if unit != "text" {
                    assert!(self.value(name).is_finite(), "{name}");
                }
            }
        }
        fn change(&mut self, changes: Value) {
            self.run("parameters.change", json!({ "changes": changes })).unwrap();
        }
        fn expression(&self, name: &str) -> &str {
            &self.0.iter().find(|(n, _, _)| n == name).unwrap().1
        }
    }

    impl Host for Design {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            let text = |v: &Value| v.as_str().unwrap().to_string();
            match command {
                "parameters.add" => {
                    assert!(self.0.iter().all(|(n, _, _)| args["name"] != *n), "{} is taken", args["name"]);
                    self.0.push((text(&args["name"]), text(&args["expression"]), text(&args["unit"])));
                }
                "parameters.change" => {
                    for (name, e) in args["changes"].as_object().unwrap() {
                        self.0.iter_mut().find(|(n, _, _)| n == name).expect("only what the design holds changes").1 = text(e);
                    }
                }
                "parameters.list" => {
                    let rows: Vec<Value> = (self.0.iter())
                        .map(|(n, e, unit)| match unit.as_str() {
                            "text" => json!({"name": n, "expression": e, "unit": unit, "text": e, "value": null}),
                            _ => json!({"name": n, "expression": e, "unit": unit, "value": self.value(n)}),
                        })
                        .collect();
                    return Ok(json!({ "parameters": rows }));
                }
                _ => panic!("{command}"),
            }
            self.check();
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
    fn derived_values_follow_the_nozzle_and_the_layer_they_come_from() {
        let mut d = Design::default();
        write(&mut d, &Settings::default(), &Settings::default(), false).unwrap();
        assert_eq!(d.expression("print_line"), "1.05 * print_nozzle");
        assert_eq!(d.expression("print_gap_z"), "2 * print_layer");
        assert_eq!(d.expression("print_overhang"), "max(35 deg, min(75 deg, atan(0.5 * print_line / print_layer)))");
        assert_eq!(read(&mut d).unwrap().printer, Printer::default());
        // A 0.6 mm nozzle on 0.3 mm layers: the line, the gap above and the overhang follow.
        d.change(json!({"print_nozzle": "0.6 mm", "print_layer": "0.3 mm"}));
        let p = read(&mut d).unwrap().printer;
        assert!(near(p.line, 0.63) && near(p.gap_z, 0.6) && near(p.overhang, overhang_limit(0.63, 0.3)), "{p:?}");
        // A 0.25 mm nozzle on 0.2 mm layers: arctan(0.65625) is 33.3°, kept at 35°.
        d.change(json!({"print_nozzle": "0.25 mm", "print_layer": "0.2 mm"}));
        let p = read(&mut d).unwrap().printer;
        assert!(near(p.line, 0.2625) && near(p.gap_z, 0.4) && p.overhang == 35.0, "{p:?}");
        // Written back as read, they stay rules.
        let s = read(&mut d).unwrap();
        write(&mut d, &s, &s, false).unwrap();
        assert_eq!(d.expression("print_line"), "1.05 * print_nozzle");
        assert_eq!(d.expression("print_overhang"), OVERHANG_RULE);
        // A value set apart from its rule stays a number and no longer follows; the overhang,
        // still what its rule gives, goes on following the line set.
        let mut s = read(&mut d).unwrap();
        (s.printer.line, s.printer.gap_z) = (0.3, 0.5);
        s.printer.overhang = overhang_limit(0.3, s.printer.layer);
        write(&mut d, &s, &s, false).unwrap();
        assert_eq!((d.expression("print_line"), d.expression("print_gap_z")), ("0.3 mm", "0.5 mm"));
        d.change(json!({"print_nozzle": "0.3 mm", "print_layer": "0.15 mm"}));
        let p = read(&mut d).unwrap().printer;
        assert!(p.line == 0.3 && p.gap_z == 0.5 && near(p.overhang, overhang_limit(0.3, 0.15)), "{p:?}");
    }

    #[test]
    fn writing_adds_what_is_missing_and_changes_the_rest_at_once() {
        let current = Settings { found: vec!["omi_scale".into(), "print_layer".into()], ..Settings::default() };
        let mut wanted = Settings { scale: Scale { n: 16.0 }, ..Settings::default() };
        wanted.printer.layer = 0.16;
        let mut design = Design::default();
        for (name, e, unit) in [("omi_scale", "10", ""), ("print_layer", "0.2 mm", "mm")] {
            design.0.push((name.into(), e.into(), unit.into()));
        }
        let mut log = Log { design, sent: Vec::new() };
        write(&mut log, &wanted, &current, false).unwrap();
        let adds: Vec<&Value> = log.sent.iter().filter(|(c, _)| c == "parameters.add").map(|(_, a)| a).collect();
        let changes: Vec<&Value> = log.sent.iter().filter(|(c, _)| c == "parameters.change").map(|(_, a)| a).collect();
        assert_eq!(adds.len(), parameters(&wanted).len() - 2);
        assert_eq!(changes, [&json!({"changes": {"omi_scale": "16", "print_layer": "0.16 mm"}})]);
        let nozzle = adds.iter().find(|a| a["name"] == "print_nozzle").unwrap();
        assert_eq!((&nozzle["expression"], &nozzle["unit"]), (&json!("0.4 mm"), &json!("mm")));
        let material = adds.iter().find(|a| a["name"] == "print_material").unwrap();
        assert_eq!((&material["expression"], &material["unit"]), (&json!("PETG"), &json!("text")));
        // The gap above was left at two of the old layers, so it is a number now.
        let gap_z = adds.iter().find(|a| a["name"] == "print_gap_z").unwrap();
        assert_eq!(gap_z["expression"], "0.4 mm");
        // Only the missing ones: no change.
        let mut log = Log { design: Design::default(), sent: Vec::new() };
        write(&mut log, &wanted, &current, true).unwrap();
        assert!(log.sent.iter().all(|(c, _)| c == "parameters.add"));
    }

    /// A design that records the commands it is sent.
    struct Log {
        design: Design,
        sent: Vec<(String, Value)>,
    }

    impl Host for Log {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            self.sent.push((command.into(), args.clone()));
            self.design.run(command, args)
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
    fn every_setting_has_a_parameter_that_reads_back() {
        // Every value away from its default, the rules' among them.
        let p = Printer {
            nozzle: 0.6,
            layer: 0.28,
            line: 0.68,
            bed: [220.0, 230.0, 240.0],
            margin: 4.0,
            hole_comp: 0.15,
            overhang: 50.0,
            bridge: 8.0,
            elephant_foot: 0.25,
            gap: 0.35,
            gap_z: 0.5,
            fit_press: -0.08,
            fit_snug: 0.12,
            fit_sliding: 0.32,
            fit_loose: 0.6,
            material: "PA-CF".into(),
        };
        let s = Settings { scale: Scale { n: 24.0 }, printer: p, found: Vec::new() };
        let mut d = Design::default();
        write(&mut d, &s, &Settings::default(), false).unwrap();
        let read = read(&mut d).unwrap();
        assert_eq!((read.scale, &read.printer), (s.scale, &s.printer));
        assert_eq!(read.printer.material_kind(), Some(Material::PaFilled));
        // Every parameter written is one reading finds.
        let mut names: Vec<&str> = parameters(&s).iter().map(|(n, ..)| *n).collect();
        let mut found: Vec<&str> = read.found.iter().map(String::as_str).collect();
        names.sort_unstable();
        found.sort_unstable();
        assert_eq!(found, names);
    }

    /// What SolidCraft 0.51.2's `parameters.list {"filter": "user"}` replied in a design holding a
    /// `width` of its own and the parameters [`write`] adds for the defaults, after
    /// `parameters.change` set `print_nozzle` to 0.6 mm and `print_layer` to 0.25 mm. Recorded with
    /// `solidcraft-cli run steps.json --results --json-out out.json --param-check strict`.
    const RECORDED: &str = include_str!("../fixtures/parameters-list.json");

    #[test]
    fn a_reply_solidcraft_gave_reads_and_writes_back_unchanged() {
        let reply: Value = serde_json::from_str(RECORDED).unwrap();
        let s = from_parameters(&reply).unwrap();
        // The nozzle and the layer set, and what SolidCraft derived from them: the line 1.05 ×
        // 0.6, two layers above, and arctan(0.5 · 0.63 / 0.25), 51.6°.
        let p = &s.printer;
        assert_eq!((p.nozzle, p.layer), (0.6, 0.25));
        assert!(near(p.line, 0.63) && near(p.gap_z, 0.5) && near(p.overhang, overhang_limit(0.63, 0.25)), "{p:?}");
        assert!((p.overhang - 51.56).abs() < 0.01);
        // The rest are the defaults.
        let d = Printer::default();
        let rest = Printer { nozzle: d.nozzle, layer: d.layer, line: d.line, gap_z: d.gap_z, overhang: d.overhang, ..p.clone() };
        assert_eq!(rest, d);
        assert_eq!(s.scale, Scale::DEFAULT);
        assert_eq!(s.found.len(), parameters(&s).len());
        // Written back, every parameter keeps the expression the design holds, the rules too.
        let held = |name: &str| {
            let rows = reply["parameters"].as_array().unwrap();
            rows.iter().find(|r| r["name"] == name).and_then(|r| r["expression"].as_str()).unwrap().to_string()
        };
        for (name, expression, ..) in parameters(&s) {
            assert_eq!(expression, held(name), "{name}");
        }
    }
}
