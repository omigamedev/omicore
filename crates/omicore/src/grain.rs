//! Layer lines (plan 5.3): which way a printed body's layers run against the loads it carries.
//!
//! An FDM part is weakest across its layers: pulled or bent so its layers part, it holds about half
//! of what it holds along them (0.55 in PLA, 0.46 in PETG, 0.29 in ASA printed in the open, 0.51 in
//! PA-CF; [`across`]). A body's layers lie square to its print direction, the normal of its print
//! face turned up, so a generator that marks the face also fixes which of the body's loads run
//! along its layers and which cross them.
//!
//! A generator declares, for each printed body, its main service loads in the body's own frame
//! ([`Load`]: a pull, a bend, a snap, a shear, a twist, a hoop, a thread or a press, each along or
//! about an axis) and what it has against any that cross the layers ([`By`]: steel through it, a
//! screw squeezing the layers, a root sized for it). [`judge`] says of each whether it is strong,
//! weak but mitigated, or weak, in one line; [`Grain::report`] puts a body's lines in the reply,
//! and [`crate::model::Run::layers`] does that for a run's parts, a weak load that nothing mitigates
//! being a warning. [`audit`] is what a plugin's tests hold every reply to.
//!
//! Pure: no host calls.

use crate::hardware::Material;
use serde_json::{json, Value};

pub type V3 = [f64; 3];

pub const X: V3 = [1.0, 0.0, 0.0];
pub const Y: V3 = [0.0, 1.0, 0.0];
pub const Z: V3 = [0.0, 0.0, 1.0];

/// How a load works on a feature, with respect to its axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Pulled along the axis: a link, a tie, a tab pulled off its body.
    Pull,
    /// A slender feature whose length runs along the axis, bent: an arm, a post, an ear, a tower.
    Bend,
    /// A cantilever along the axis flexed to snap over something, again and again: a snap hook, a
    /// cup's finger, a latch.
    Snap,
    /// A pin or a stud along the axis, sheared across it: a hinge pin, a ball stud's neck.
    Shear,
    /// Torque carried along the axis from one end of the feature to the other: a shaft, a dogbone,
    /// a hub whose spline and arm are at different heights. Torque that comes in and goes out in
    /// the same layers (a flat gear's bore and teeth) is not a twist.
    Twist,
    /// A ring or a boss about the axis pushed open from inside: a press fit, a bearing, a
    /// self-tapping screw, a heat-set insert.
    Hoop,
    /// A thread along the axis, printed or cut by a screw, pulled out along it.
    Thread,
    /// Pressed along the axis: it closes the layers.
    Press,
}

impl Kind {
    /// The word the reply's lists give it.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Pull => "pull",
            Kind::Bend => "bending",
            Kind::Snap => "snap flex",
            Kind::Shear => "shear",
            Kind::Twist => "torsion",
            Kind::Hoop => "hoop",
            Kind::Thread => "thread pull-out",
            Kind::Press => "compression",
        }
    }

    /// Whether the load is strong with its axis in the layers (and weak across them), or the other
    /// way round (a hoop, a thread), or strong either way (a press).
    fn wants(self) -> Wants {
        match self {
            Kind::Pull | Kind::Bend | Kind::Snap | Kind::Shear | Kind::Twist => Wants::Lying,
            Kind::Hoop | Kind::Thread => Wants::Standing,
            Kind::Press => Wants::Either,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wants {
    Lying,
    Standing,
    Either,
}

/// What a body has against a load that crosses its layers.
#[derive(Clone, Debug, PartialEq)]
pub enum By {
    /// Steel carries it across the layers: a screw, a pin, a shaft, an insert through the feature.
    Steel(String),
    /// A screw squeezes the layers together, so the load must first undo its preload.
    Clamp(String),
    /// The feature is sized for its strength across the layers: a thick, filleted or gusseted root.
    Sized(String),
    /// The feature is too small for its load, whichever way its layers run: a key's flat that
    /// bears less than the shaft it keys carries. Weak, even the right way to its layers.
    Short(String),
}

/// One of a body's main service loads: what it works on (`what`, in the reply's words: "the arm",
/// "the pin's ears"), how, along or about which axis of the body's own frame, and what mitigates
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct Load {
    pub kind: Kind,
    pub axis: V3,
    pub what: String,
    pub by: Option<By>,
}

impl Load {
    pub fn new(kind: Kind, what: impl Into<String>, axis: V3) -> Load {
        Load {
            kind,
            axis,
            what: what.into(),
            by: None,
        }
    }

    /// Steel carries it: `how` names the steel, "the M3 screw through its neck".
    pub fn steel(mut self, how: impl Into<String>) -> Load {
        self.by = Some(By::Steel(how.into()));
        self
    }

    /// A screw squeezes the layers together: `how` names it.
    pub fn clamped(mut self, how: impl Into<String>) -> Load {
        self.by = Some(By::Clamp(how.into()));
        self
    }

    /// The feature is sized for its strength across the layers: `how` says how.
    pub fn sized(mut self, how: impl Into<String>) -> Load {
        self.by = Some(By::Sized(how.into()));
        self
    }

    /// The feature is too small for its load, however its layers run: `how` says by how much.
    /// Judged weak, so that no line calls it strong for its orientation alone.
    pub fn short(mut self, how: impl Into<String>) -> Load {
        self.by = Some(By::Short(how.into()));
        self
    }

    /// A bore with `wall` mm of wall round it: sized when that is [`WALL_LINES`] printed lines
    /// (`line` mm) or more, left weak when thinner.
    pub fn walled(self, wall: f64, line: f64) -> Load {
        if wall >= WALL_LINES * line - 1e-9 {
            let w = (wall * 100.0).round() / 100.0;
            self.sized(format!("{w} mm of wall round it, {WALL_LINES} printed lines or more"))
        } else {
            self
        }
    }
}

/// The printed lines of wall a bore lying in the layers wants round it to be sized for being
/// pushed open (the A-arm's hinge boss, the hub carrier's pin boss).
pub const WALL_LINES: f64 = 3.0;

/// A pull along `axis`.
pub fn pull(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Pull, what, axis)
}

/// A slender feature along `axis`, bent.
pub fn bend(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Bend, what, axis)
}

/// A cantilever along `axis` flexed to snap.
pub fn snap(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Snap, what, axis)
}

/// A pin along `axis`, sheared across it.
pub fn shear(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Shear, what, axis)
}

/// Torque carried along `axis`.
pub fn twist(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Twist, what, axis)
}

/// A ring about `axis` pushed open.
pub fn hoop(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Hoop, what, axis)
}

/// A thread along `axis` pulled out.
pub fn thread(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Thread, what, axis)
}

/// Pressed along `axis`.
pub fn press(what: impl Into<String>, axis: V3) -> Load {
    Load::new(Kind::Press, what, axis)
}

/// What [`judge`] says of a load.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Strong,
    Mitigated,
    Weak,
}

impl Verdict {
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Strong => "strong",
            Verdict::Mitigated => "mitigated",
            Verdict::Weak => "weak",
        }
    }
}

/// How far a feature's axis may lean out of the layers and still count as lying in them, and how
/// far from upright it may lean and still count as standing: 30°. Across-layer strength falls
/// fast with the angle (a quarter of the way at 30°, half at 45°, by the Tsai–Hill rule with the
/// ratios of [`across`]), so a feature leaning more than 30° either way is judged by its worse case.
pub const LEAN_DEG: f64 = 30.0;

/// The share of its strength along its layers that a part keeps pulled or bent across them, in
/// `material` (the printer profile's): the standing-hook tests of CNC Kitchen (bending, the way RC
/// parts fail) for PLA, PETG and ASA, Bambu Lab's PAHT-CF datasheet (tensile Z/XY) for filled
/// nylon, and the plan's design assumption of 0.5 where no test on a common rig was found
/// (unfilled nylon, PC). ABS is taken as ASA, its near twin, printed in the open. None for TPU,
/// whose layers fuse as well as its lines and which carries no structural load here. The second
/// value says where the number comes from.
pub fn across(material: &str) -> Option<(f64, &'static str)> {
    let upper = material.to_ascii_uppercase();
    if upper.contains("TPU") || upper.contains("TPE") {
        return None;
    }
    Some(match Material::from_name(material) {
        Some(Material::Pla) => (0.55, "CNC Kitchen's standing hooks"),
        Some(Material::Petg) => (0.46, "CNC Kitchen's standing hooks"),
        Some(Material::Asa) => (0.29, "CNC Kitchen's standing hooks, no enclosure"),
        Some(Material::Abs) => (0.29, "taken as ASA's, no enclosure"),
        Some(Material::PaFilled) => (0.51, "Bambu Lab's PAHT-CF datasheet"),
        Some(Material::Pa) => (0.5, "assumed"),
        None => (0.5, "assumed"),
    })
}

/// A round tensile strength along the layers of a solid print in `material` (MPa), for rough
/// estimates only: PAHT-CF from Bambu Lab's datasheet (88 MPa XY); the rest typical datasheet
/// values of common brands, rounded down: PLA 50, PETG 45, ABS and ASA 40, nylon and the rest 50.
/// None for TPU, as [`across`].
pub fn along(material: &str) -> Option<f64> {
    across(material)?;
    Some(match Material::from_name(material) {
        Some(Material::Pla) => 50.0,
        Some(Material::Petg) => 45.0,
        Some(Material::Asa) | Some(Material::Abs) => 40.0,
        Some(Material::PaFilled) => 88.0,
        Some(Material::Pa) | None => 50.0,
    })
}

/// The share for the reply's line: "about 0.46 of its strength along them in PETG".
fn share(material: &str) -> String {
    let f = across(material).map_or(1.0, |a| a.0);
    format!("about {f} of the strength along them in {material}")
}

/// How far `axis` stands out of the layers of a body printed along `up`: the sine of its angle to
/// the layers' plane, 0 lying in them, 1 standing square to them. None for an axis of no length.
pub fn rise(axis: V3, up: V3) -> Option<f64> {
    let (a, u) = (norm(axis), norm(up));
    if !(a > 1e-12 && u > 1e-12) {
        return None;
    }
    Some(
        ((axis[0] * up[0] + axis[1] * up[1] + axis[2] * up[2]) / (a * u))
            .abs()
            .min(1.0),
    )
}

fn norm(v: V3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// What a load comes to on a body printed along `up` (the print face's normal turned up, in the
/// same frame as the load's axis) in `material`: strong, mitigated or weak, and a line that says
/// why, beginning with what it works on. An axis of no length is judged as the worse case.
pub fn judge(load: &Load, up: V3, material: &str) -> (Verdict, String) {
    let rise = rise(load.axis, up);
    let lying = rise.is_some_and(|r| r <= LEAN_DEG.to_radians().sin() + 1e-9);
    let standing = rise.is_some_and(|r| r >= LEAN_DEG.to_radians().cos() - 1e-9);
    let strong = match load.kind.wants() {
        Wants::Lying => lying,
        Wants::Standing => standing,
        Wants::Either => true,
    };
    let what = &load.what;
    if let (true, Some(By::Short(s))) = (strong, &load.by) {
        let why = match load.kind {
            Kind::Press => "pressed, which closes the layers",
            _ => "the right way to its layers",
        };
        return (Verdict::Weak, format!("{what}: {why}, but short of its load: {s}: weak"));
    }
    if strong {
        let why = match load.kind {
            Kind::Pull => "pulled along the layers",
            Kind::Bend => "bent with the length in the layers",
            Kind::Snap => "flexed with the length in the layers",
            Kind::Shear => "lying in the layers, so a shear cuts across the lines",
            Kind::Twist => {
                "twisted about an axis in the layers, so no one layer carries the torque"
            }
            Kind::Hoop => "standing across the layers, wrapped in whole lines",
            Kind::Thread => "standing across the layers, each turn of the thread in whole lines",
            Kind::Press => "pressed, which closes the layers",
        };
        return (Verdict::Strong, format!("{what}: {why}: strong"));
    }
    let slants = !lying && !standing;
    let how = match (load.kind, slants) {
        (Kind::Pull, false) => "pulled across the layers",
        (Kind::Bend, false) => "standing across the layers and bent, which pulls them apart",
        (Kind::Snap, false) => {
            "flexed standing across the layers, which pulls them apart at each flex"
        }
        (Kind::Shear, false) => "standing across the layers, so a shear runs along one of them",
        (Kind::Twist, false) => {
            "twisted about an axis across the layers, so each layer carries all the torque in shear"
        }
        (Kind::Hoop, false) => {
            "lying in the layers, so being pushed open splits a layer at the sides"
        }
        (Kind::Thread, false) => {
            "lying in the layers, so a pull tears the layers apart above and below the thread"
        }
        (Kind::Hoop | Kind::Thread, true) => {
            "slanting across the layers, so being pushed open or pulled splits a layer"
        }
        (_, true) => "slanting across the layers, which the load pulls apart",
        (Kind::Press, _) => unreachable!("a press is strong"),
    };
    // Short of its load is weak in any material: in TPU, whose layers bond about as well as its
    // lines, the section is short all the same (#93).
    if let Some(By::Short(s)) = &load.by {
        let tail = match across(material) {
            Some(_) => share(material),
            None => format!("in {material}, whose layers bond about as well as its lines, as short along them"),
        };
        return (Verdict::Weak, format!("{what}: {how}, and short of its load: {s}: weak, {tail}"));
    }
    // TPU's layers bond about as well as its lines: nothing is weak across them.
    if across(material).is_none() {
        return (Verdict::Strong, format!("{what}: {how}, but in {material}, whose layers bond about as well as its lines: strong"));
    }
    match &load.by {
        Some(By::Short(_)) => unreachable!("judged above"),
        None => (
            Verdict::Weak,
            format!("{what}: {how}: weak, {}", share(material)),
        ),
        Some(by) => {
            let but = match by {
                By::Steel(s) => format!("steel carries it: {s}"),
                By::Clamp(s) => format!("{s} squeezes the layers together"),
                By::Sized(s) => format!("sized for it: {s}"),
                By::Short(_) => unreachable!("judged above"),
            };
            (Verdict::Mitigated, format!("{what}: {how}, but {but}"))
        }
    }
}

/// A printed body's grain: the way it prints (`up`, its print face's normal turned up, in the
/// body's own frame) and its main service loads, judged in `material`.
#[derive(Clone, Debug, PartialEq)]
pub struct Grain {
    pub up: V3,
    /// How it stands, in the reply's words: "flat", "on its side", "standing on its flange".
    pub on: String,
    pub material: String,
    pub loads: Vec<Load>,
}

impl Grain {
    /// A body printed as it is drawn, +Z up, in `material`, standing `on` the way the words say.
    pub fn new(material: &str, on: impl Into<String>) -> Grain {
        Grain {
            up: Z,
            on: on.into(),
            material: material.to_string(),
            loads: Vec::new(),
        }
    }

    /// The body prints along `up` in its own frame, not +Z.
    pub fn up(mut self, up: V3) -> Grain {
        self.up = up;
        self
    }

    pub fn load(mut self, load: Load) -> Grain {
        self.loads.push(load);
        self
    }

    /// Each load's verdict and line, in the order declared.
    pub fn judged(&self) -> Vec<(Verdict, String)> {
        self.loads
            .iter()
            .map(|l| judge(l, self.up, &self.material))
            .collect()
    }

    /// The worst of its verdicts: strong for a body of no declared load.
    pub fn worst(&self) -> Verdict {
        self.judged()
            .into_iter()
            .map(|(v, _)| v)
            .max()
            .unwrap_or(Verdict::Strong)
    }

    /// The reply's entry for `body`: how it stands, and its lines by verdict (a list left out when
    /// empty).
    pub fn report(&self, body: &str) -> Value {
        let mut out = json!({"body": body, "on": self.on});
        for verdict in [Verdict::Strong, Verdict::Mitigated, Verdict::Weak] {
            let lines: Vec<String> = self
                .judged()
                .into_iter()
                .filter(|(v, _)| *v == verdict)
                .map(|(_, l)| l)
                .collect();
            if !lines.is_empty() {
                out[verdict.word()] = json!(lines);
            }
        }
        out
    }

    /// The warnings a weak load that nothing mitigates gives: `body: line`.
    pub fn warnings(&self, body: &str) -> Vec<String> {
        self.judged()
            .into_iter()
            .filter(|(v, _)| *v == Verdict::Weak)
            .map(|(_, l)| format!("{body}: {l}"))
            .collect()
    }
}

/// What a plugin's tests hold a reply to: every body the reply laid on a print face (its
/// `print_faces`) has its loads declared (an entry in its `layer_lines`), and none of them is weak but
/// those `accepted` lets be, each a body's name's start and the start of the line, with the reason
/// the test gives. Returns what breaks that, one line each: empty when the reply keeps it.
pub fn audit(out: &Value, accepted: &[(&str, &str, &str)]) -> Vec<String> {
    let layers: Vec<&Value> = out
        .get("layer_lines")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .collect();
    let declared = |body: &str| {
        layers
            .iter()
            .any(|l| l.get("body").and_then(Value::as_str) == Some(body))
    };
    let mut broken = Vec::new();
    for body in out
        .get("print_faces")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if !declared(body) {
            broken.push(format!("{body} is printed but declares no loads"));
        }
    }
    for l in &layers {
        let body = l.get("body").and_then(Value::as_str).unwrap_or_default();
        for line in l
            .get("weak")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !accepted.iter().any(|(b, start, why)| {
                body.starts_with(b) && line.starts_with(start) && !why.is_empty()
            }) {
                broken.push(format!("{body}: {line}"));
            }
        }
    }
    broken
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feature_lying_in_the_layers_is_strong_in_bending_and_weak_standing() {
        assert_eq!(judge(&bend("the arm", X), Z, "PETG").0, Verdict::Strong);
        let (v, line) = judge(&bend("the post", Z), Z, "PETG");
        assert_eq!(v, Verdict::Weak);
        assert!(
            line.starts_with("the post: standing across the layers")
                && line.ends_with("about 0.46 of the strength along them in PETG"),
            "{line}"
        );
        // A shaft printed lying on its side: its own Z lies in the layers when it prints along +Y.
        assert_eq!(judge(&shear("the pin", Z), Y, "PLA").0, Verdict::Strong);
        assert_eq!(judge(&shear("the pin", Z), Z, "PLA").0, Verdict::Weak);
    }

    #[test]
    fn a_ring_and_a_thread_want_their_axis_standing() {
        assert_eq!(judge(&hoop("the bore", Z), Z, "PETG").0, Verdict::Strong);
        assert_eq!(judge(&hoop("the bore", X), Z, "PETG").0, Verdict::Weak);
        assert_eq!(judge(&thread("the pilot", Z), Z, "PETG").0, Verdict::Strong);
        assert_eq!(judge(&thread("the pilot", Y), Z, "PETG").0, Verdict::Weak);
        assert_eq!(judge(&press("the floor", X), Z, "PETG").0, Verdict::Strong);
        assert_eq!(judge(&press("the floor", Z), Z, "PETG").0, Verdict::Strong);
    }

    #[test]
    fn a_shaft_twists_off_at_a_layer_standing_and_not_lying() {
        assert_eq!(judge(&twist("the shaft", Z), Z, "PA-CF").0, Verdict::Weak);
        assert_eq!(judge(&twist("the shaft", X), Z, "PA-CF").0, Verdict::Strong);
        assert!(judge(&twist("the shaft", Z), Z, "PA-CF").1.contains("0.51"));
    }

    #[test]
    fn a_feature_leaning_more_than_thirty_degrees_is_judged_by_its_worse_case() {
        let lean = |deg: f64| [deg.to_radians().cos(), 0.0, deg.to_radians().sin()];
        assert_eq!(
            judge(&bend("the arm", lean(29.0)), Z, "PLA").0,
            Verdict::Strong
        );
        assert_eq!(
            judge(&bend("the arm", lean(45.0)), Z, "PLA").0,
            Verdict::Weak
        );
        assert!(judge(&bend("the arm", lean(45.0)), Z, "PLA")
            .1
            .contains("slanting"));
        assert_eq!(
            judge(&hoop("the bore", lean(61.0)), Z, "PLA").0,
            Verdict::Strong
        );
        assert_eq!(
            judge(&hoop("the bore", lean(45.0)), Z, "PLA").0,
            Verdict::Weak
        );
        // No axis: the worse case.
        assert_eq!(judge(&bend("the arm", [0.0; 3]), Z, "PLA").0, Verdict::Weak);
    }

    #[test]
    fn steel_a_clamp_or_a_sized_root_mitigate_a_weak_load_and_say_so() {
        let (v, line) = judge(
            &bend("the stud's neck", Z).steel("the M3 screw through it"),
            Z,
            "PETG",
        );
        assert_eq!(v, Verdict::Mitigated);
        assert!(
            line.ends_with("but steel carries it: the M3 screw through it"),
            "{line}"
        );
        assert_eq!(
            judge(&pull("the boss", Z).clamped("the M3 screw"), Z, "PETG").0,
            Verdict::Mitigated
        );
        assert_eq!(
            judge(
                &bend("the leg", Z).sized("a 3 mm fillet and two gussets"),
                Z,
                "PETG"
            )
            .0,
            Verdict::Mitigated
        );
        // A strong load stays strong, whatever it has.
        assert_eq!(
            judge(&bend("the arm", X).steel("a pin"), Z, "PETG").0,
            Verdict::Strong
        );
        // But one too small for its load is weak, either way to its layers.
        let (v, line) = judge(&press("the flat", Z).short("it bears 0.2 times the shaft"), Z, "PETG");
        assert_eq!((v, line.as_str()), (Verdict::Weak, "the flat: pressed, which closes the layers, but short of its load: it bears 0.2 times the shaft: weak"));
        assert_eq!(judge(&bend("the post", Z).short("thin"), Z, "PETG").0, Verdict::Weak);
        // In TPU too, the wrong way to its layers or the right way: short is short (#93), though
        // TPU's layers make nothing else weak.
        for material in ["TPU", "TPU 95A"] {
            let (v, line) = judge(&bend("the post", Z).short("it carries 0.6 times its load"), Z, material);
            assert_eq!(v, Verdict::Weak, "{line}");
            assert_eq!(line, format!("the post: standing across the layers and bent, which pulls them apart, and short of its load: it carries 0.6 times its load: weak, in {material}, whose layers bond about as well as its lines, as short along them"));
            assert_eq!(judge(&bend("the arm", X).short("thin"), Z, material).0, Verdict::Weak);
            assert_eq!(judge(&bend("the post", Z), Z, material).0, Verdict::Strong);
            assert_eq!(judge(&bend("the post", Z).sized("thick"), Z, material).0, Verdict::Strong);
        }
    }

    #[test]
    fn each_material_has_a_rough_strength_along_the_layers_but_tpu() {
        assert_eq!(along("PLA"), Some(50.0));
        assert_eq!(along("PETG"), Some(45.0));
        assert_eq!(along("PA-CF"), Some(88.0));
        assert_eq!(along("TPU 95A"), None);
    }

    #[test]
    fn each_material_has_its_share_across_the_layers() {
        assert_eq!(across("PLA").map(|a| a.0), Some(0.55));
        assert_eq!(across("petg").map(|a| a.0), Some(0.46));
        assert_eq!(across("ASA").map(|a| a.0), Some(0.29));
        assert_eq!(across("PA6-CF").map(|a| a.0), Some(0.51));
        assert_eq!(across("PC").map(|a| a.0), Some(0.5));
        assert_eq!(across("TPU 95A"), None);
        // Not derated in TPU: a load across its layers is no weakness and no warning.
        let (v, line) = judge(&bend("the post", Z), Z, "TPU 95A");
        assert_eq!(v, Verdict::Strong);
        assert!(line.ends_with("in TPU 95A, whose layers bond about as well as its lines: strong"), "{line}");
        assert!(Grain::new("TPU 95A", "flat").load(bend("the post", Z)).warnings("Bumper").is_empty());
    }

    #[test]
    fn a_body_reports_its_lines_by_verdict_and_warns_of_the_weak_ones() {
        let g = Grain::new("PETG", "flat")
            .load(bend("the arm", X))
            .load(hoop("the hinge bore", Y).sized("three lines of wall"))
            .load(bend("the ear", Z));
        let r = g.report("Arm");
        assert_eq!(r["on"], json!("flat"));
        assert_eq!(r["strong"].as_array().map(Vec::len), Some(1));
        assert_eq!(r["mitigated"].as_array().map(Vec::len), Some(1));
        assert_eq!(r["weak"].as_array().map(Vec::len), Some(1));
        assert_eq!(g.worst(), Verdict::Weak);
        assert_eq!(g.warnings("Arm").len(), 1);
        assert!(g.warnings("Arm")[0].starts_with("Arm: the ear: standing across"));
        assert_eq!(
            Grain::new("PLA", "flat")
                .load(bend("a", X))
                .report("A")
                .get("weak"),
            None
        );
    }

    #[test]
    fn the_audit_finds_bodies_without_loads_and_weak_loads_not_accepted() {
        let out = json!({
            "print_faces": ["Arm 70", "Pin 3"],
            "layer_lines": [{"body": "Arm 70", "on": "flat", "strong": ["the arm: bent with the length in the layers: strong"], "weak": ["the ear: standing across the layers and bent: weak"]}],
        });
        let broken = audit(&out, &[]);
        assert_eq!(broken.len(), 2, "{broken:?}");
        assert!(broken
            .iter()
            .any(|b| b == "Pin 3 is printed but declares no loads"));
        let accepted = [("Arm", "the ear: standing", "the ear is a squat arch")];
        assert_eq!(
            audit(&out, &accepted),
            ["Pin 3 is printed but declares no loads"]
        );
        // An acceptance without a reason accepts nothing.
        assert_eq!(audit(&out, &[("Arm", "the ear", "")]).len(), 2);
    }
}
