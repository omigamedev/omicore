//! The plugin's commands: each entry's form, and how it builds what the form asks for.

pub mod cone;
pub mod cycloid;
pub mod cylindrical;
pub mod gearbox;
pub mod mech;
pub mod rack;
pub mod ring;
pub mod worm;

use crate::bore::{fit_fields, Bore, Fit, Hub};
use crate::model::{Run, V3};
use omicore::grain::{self, Grain, Load};
use crate::outline::Piece;
use crate::schema::{choice, flag, int, num, opt, Entry, Field, Opt, Params, When};
use crate::settings::{self, Printer};
use crate::sketch::{Plane, Sketch};
use crate::{Failure, Host};
use serde_json::{json, Value};

/// A geometry module's refusal: the input it blames, and why.
pub(crate) type Refusal = (&'static str, String);

pub(crate) fn refuse((field, why): Refusal) -> Failure {
    Failure::Input(field, why)
}

/// The same refusal, blamed on `to` when it blames `from`: a mate's tooth count is its own field.
pub(crate) fn blame(from: &'static str, to: &'static str) -> impl Fn(Refusal) -> Failure {
    move |(field, why)| Failure::Input(if field == from { to } else { field }, why)
}

/// Every entry, in the Gears menu's order.
pub fn all() -> Vec<Entry> {
    vec![
        cylindrical::spur(),
        cylindrical::helical(),
        cylindrical::herringbone(),
        ring::internal(),
        rack::rack(),
        cone::bevel(),
        cone::hypoid(),
        worm::worm(),
        cylindrical::worm_wheel(),
        cycloid::cycloidal(),
        ring::planetary(),
        gearbox::planetary_gearbox(),
        gearbox::gear_train(),
        cycloid::drive(),
        gearbox::cycloidal_reducer(),
        mech::pulley(),
        mech::sprocket(),
        mech::ratchet(),
        mech::geneva(),
    ]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Checks the inputs of `entry` against its form: their types, ranges and choices.
pub fn check(entry: &str, values: &Value) -> Result<(), Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", "unknown entry".into()))?;
    Params::check(&declared, values).map(|_| ())
}

/// Builds what `entry` makes from its inputs. Every input is checked before the first command that
/// changes the design, so a refused input leaves it as it was: only the run's [`Context`] is read
/// first.
pub fn build(host: &mut dyn Host, entry: &str, values: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", "unknown entry".into()))?;
    let p = Params::check(&declared, values)?;
    let ctx = Context::read(host, &p)?;
    let mut out = match entry {
        "spur" | "helical" | "herringbone" | "worm-wheel" => cylindrical::build(host, entry, &p, &ctx),
        "internal" | "planetary" => ring::build(host, entry, &p, &ctx),
        "rack" => rack::build(host, &p, &ctx),
        "bevel" | "hypoid" => cone::build(host, entry, &p, &ctx),
        "worm" => worm::build(host, &p, &ctx),
        "cycloidal" | "cycloidal-drive" => cycloid::build(host, entry, &p, &ctx),
        "pulley" | "sprocket" | "ratchet" | "geneva" => mech::build(host, entry, &p, &ctx),
        "planetary-gearbox" | "gear-train" | "cycloidal-reducer" => gearbox::build(host, entry, &p, &ctx),
        _ => Err(Failure::Input("entry", "unknown entry".into())),
    }?;
    warn(&mut out, ctx.warnings);
    Ok(out)
}

/// The commands a run reads before it builds: they change nothing, so a refusal after them still
/// leaves the design as it was.
pub const READS: [&str; 2] = ["plugin.preview", "parameters.list"];

/// The printer profile's parameters a printed part's fit is made of ([`Fit::of`]).
const FIT_PARAMETERS: [&str; 4] = ["print_hole_comp", "print_fit_press", "print_fit_snug", "print_fit_sliding"];

/// What a run knows besides its inputs: whether it is a form's preview, and the printer.
pub struct Context {
    /// A form's live preview (`plugin.preview`): the slow gears are built lighter, and no part's
    /// print face is marked. A run whose result is kept builds everything.
    pub preview: bool,
    /// The printer profile, from the design's parameters when the part is printed (the defaults,
    /// unused, otherwise).
    pub printer: Printer,
    /// What the reply warns of: the profile's parameters that are no use, which the part does not
    /// read.
    pub warnings: Vec<String>,
}

impl Context {
    /// Asks the design whether this run is a preview, and, for a printed part, reads the printer
    /// profile: one `parameters.list`. A parameter too bad to use refuses the run, naming it, only
    /// when the part's fit is made of it (the hole compensation, the press, snug and sliding fits);
    /// another keeps its default, which a gear never reads, and the reply warns of it.
    fn read(host: &mut dyn Host, p: &Params) -> Result<Context, Failure> {
        let preview = host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool).unwrap_or(false);
        let (mut printer, mut warnings) = (Printer::default(), Vec::new());
        if Fit::printed(p) {
            let (s, bad) = settings::parse(&host.run("parameters.list", json!({"filter": "user"}))?);
            for (name, why) in bad {
                if FIT_PARAMETERS.contains(&name) {
                    let why = format!("the design's {name} {why}, and a printed part's holes take it: OmiPrint's Printer profile repairs it, or Machining or Custom leaves it unread");
                    return Err(Failure::Input("fit", why));
                }
                warnings.push(format!("the design's {name} {why}: the gear does not use it, and OmiPrint's Printer profile repairs it"));
            }
            printer = s.printer;
        }
        Ok(Context { preview, printer, warnings })
    }

    /// The fit the inputs ask for: a printed part's holes take the printer's hole compensation and
    /// a fit class on top, snug for a bore on its shaft, sliding for a hole the part turns on.
    pub fn fit(&self, p: &Params, module: f64) -> Fit {
        Fit::of(p, module, &self.printer)
    }

    /// Starts the run that makes the parts `stems`, on the plane the inputs give.
    pub fn start<'h>(&self, host: &'h mut dyn Host, stems: &[String], p: &Params) -> Result<Run<'h>, Failure> {
        Ok(Run::start(host, stems, p.choice("plane"))?.previewing(self.preview))
    }

    /// A printed body's grain ([`grain`]) in the profile's material, standing `on` the way the
    /// words say: +Z up as it is drawn, unless `up` says otherwise. A machined part (Made by:
    /// Machining) is judged in the default profile's material, as if it were printed.
    pub fn grain(&self, on: &str) -> Grain {
        Grain::new(&self.printer.material, on)
    }

    /// `load` on a bore lying in the layers with `wall` round it: sized at three printed lines.
    pub fn walled(&self, load: Load, wall: f64) -> Load {
        load.walled(wall, self.printer.line)
    }

    /// How many times what a printed shaft `shaft` mm across carries along its layers a ring from
    /// `inner` to `outer` carries twisted across its layers, at the profile's share across them:
    /// its section π (ro⁴ − ri⁴) / 2 ro against the shaft's π r³ / 2, as OmiDrive and OmiWheels
    /// size their hubs. None in a material whose layers hold as its lines do.
    pub fn shaft_times(&self, inner: f64, outer: f64, shaft: f64) -> Option<f64> {
        let (share, _) = grain::across(&self.printer.material)?;
        Some(share * (outer.powi(4) - inner.powi(4)) / (outer * (shaft / 2.0).powi(3)))
    }

    /// `load`, a hub or a ring from `inner` to `outer` twisted about its axis across its layers:
    /// sized when it carries what a printed shaft `shaft` mm across carries along them
    /// ([`Context::shaft_times`]).
    pub fn hub_twist(&self, load: Load, inner: f64, outer: f64, shaft: f64) -> Load {
        match self.shaft_times(inner, outer, shaft) {
            Some(times) if times >= 1.0 => load.sized(format!("across its layers it carries {} times what a printed {} mm shaft carries along them", floor1(times), round(shaft))),
            _ => load,
        }
    }

    /// How many times the torque its own teeth carry a gear's root, a ring from `inner` (0: solid)
    /// to `outer`, carries twisted across its layers: the teeth as Lewis has them, `meshes` at a
    /// time each pushed at the pitch radius with σ b m Y, bent along the layers; the root in shear
    /// across them at the profile's share of half that strength, its section π (ro⁴ − ri⁴) / 2 ro.
    /// None in a material whose layers hold as its lines do.
    pub(crate) fn teeth_times(&self, inner: f64, outer: f64, teeth: &Teeth) -> Option<f64> {
        let (share, _) = grain::across(&self.printer.material)?;
        let root = std::f64::consts::PI * (outer.powi(4) - inner.powi(4)) / (2.0 * outer);
        let carried = f64::from(teeth.meshes) * teeth.face * teeth.module * lewis(teeth.teeth, teeth.pressure_angle) * teeth.pitch_radius;
        Some(share * 0.5 * root / carried)
    }

    /// `load`, a gear's root from `inner` to `outer` twisted across its layers by the torque its
    /// `teeth` drive: sized when it carries what they do ([`Context::teeth_times`]).
    pub(crate) fn teeth_twist(&self, load: Load, inner: f64, outer: f64, teeth: &Teeth) -> Load {
        match self.teeth_times(inner, outer, teeth) {
            Some(times) if times >= 1.0 => load.sized(format!(
                "its root, {} mm across, carries across its layers {} times the torque its teeth carry bent along theirs (Lewis, shear taken as half the strength)",
                round(2.0 * outer),
                floor1(times)
            )),
            _ => load,
        }
    }
}

/// The grain of a toothed wheel lying on its face: its teeth (`teeth` says what bends them) bent
/// along its layers, its bore a ring of whole lines, and a hub on it twisted across them between
/// the wheel and its shaft.
pub(crate) fn flat_wheel(ctx: &Context, teeth: &str, bore: &Bore, hub: Option<&Hub>) -> Grain {
    let mut g = ctx.grain("flat on its face").load(grain::bend(teeth, grain::X));
    if bore.is_some() {
        g = g.load(grain::hoop("the bore, pushed open by its shaft", grain::Z));
        if let Some(hub) = hub {
            g = g.load(ctx.hub_twist(grain::twist("the hub, twisted between the wheel and its shaft", grain::Z), bore.reach(), hub.diameter / 2.0, bore.size));
        }
    }
    g
}

/// The teeth a gear's root drives, for [`Context::teeth_times`].
pub(crate) struct Teeth {
    pub teeth: u32,
    pub module: f64,
    pub pressure_angle: f64,
    pub face: f64,
    pub pitch_radius: f64,
    /// How many meshes push on them at once: a sun's planets, one for a pinion.
    pub meshes: u32,
}

impl Teeth {
    /// The teeth of the spur `g`, `face` wide, in `meshes` meshes at once.
    pub fn of(g: &crate::gear::SpurGear, face: f64, meshes: u32) -> Teeth {
        Teeth { teeth: g.teeth, module: g.module, pressure_angle: g.pressure_angle, face, pitch_radius: g.circles().pitch, meshes }
    }
}

/// The Lewis form factor Y of a full-depth involute tooth on the module (F = σ b m Y): Shigley's
/// table for 20°, read between its counts, and for fewer than 10 teeth the 10's, which is more
/// than they have. A larger pressure angle thickens the root: 1.25 % more a degree past 20, about
/// what the 25° table gives.
pub(crate) fn lewis(teeth: u32, pressure_angle: f64) -> f64 {
    const Y: [(f64, f64); 26] = [
        (10.0, 0.201),
        (11.0, 0.226),
        (12.0, 0.245),
        (13.0, 0.261),
        (14.0, 0.277),
        (15.0, 0.290),
        (16.0, 0.296),
        (17.0, 0.303),
        (18.0, 0.309),
        (19.0, 0.314),
        (20.0, 0.322),
        (21.0, 0.328),
        (22.0, 0.331),
        (24.0, 0.337),
        (26.0, 0.346),
        (28.0, 0.353),
        (30.0, 0.359),
        (34.0, 0.371),
        (38.0, 0.384),
        (43.0, 0.397),
        (50.0, 0.409),
        (60.0, 0.422),
        (75.0, 0.435),
        (100.0, 0.447),
        (150.0, 0.460),
        (300.0, 0.472),
    ];
    let z = f64::from(teeth);
    let y = match Y.iter().position(|(n, _)| *n >= z) {
        Some(0) => Y[0].1,
        Some(i) => {
            let ((z0, y0), (z1, y1)) = (Y[i - 1], Y[i]);
            y0 + (y1 - y0) * (z - z0) / (z1 - z0)
        }
        None => 0.485,
    };
    y * (1.0 + 0.0125 * (pressure_angle - 20.0).max(0.0))
}

/// `x` to a tenth, rounded down: what a "times" says, so that it never says more than there is.
pub(crate) fn floor1(x: f64) -> f64 {
    (x * 10.0).floor() / 10.0
}

/// The push a steel pin `d` across, pressed `depth` deep into a printed hole and pushed sideways
/// `over` past the hole's mouth, takes before the hole's wall yields at the mouth, in units of the
/// plastic's strength (mm²): a rigid pin tilting in its socket presses its wall hardest at the
/// mouth, p = F / (d L) · (4 + 6 a / L), so F = d L / (4 + 6 a / L). The wall is pushed in the
/// plane of a hole standing across the layers, along them.
pub(crate) fn hold_bears(d: f64, depth: f64, over: f64) -> f64 {
    d * depth / (4.0 + 6.0 * over / depth)
}

/// The moment a push of 1 bends the root of a boss `boss` high with: the boss is the top of a
/// socket `depth` deep that holds a pin pushed `over` past its mouth, and takes the socket's
/// pressure from the mouth down, which falls in a line from F / (d L) · (4 + 6 a / L) at the mouth
/// to F / (d L) · (−2 − 6 a / L) at the far end. A boss as deep as the socket takes F (L + a).
pub(crate) fn boss_moment(depth: f64, boss: f64, over: f64) -> f64 {
    let (l, h) = (depth, boss);
    ((4.0 + 6.0 * over / l) * h * h / 2.0 - (6.0 + 12.0 * over / l) * h.powi(3) / (6.0 * l)) / l
}

/// What a printed pin `d` across, standing on its part and pushed sideways `over` above its root,
/// takes bent across its layers, in units of the plastic's strength along them (mm²): its root's
/// section π d³ / 32 over the lever, at `share` across the layers.
pub(crate) fn printed_pin_takes(d: f64, over: f64, share: f64) -> f64 {
    share * std::f64::consts::PI * d.powi(3) / (32.0 * over)
}

/// The torque a keyed bore `depth` deep bears from its shaft before its flats yield, in units of
/// the plastic's strength (mm³); None for a round bore, which keys nothing. A shaft turning in its
/// bore presses each flat from nothing at the flat's middle to most at its edge, so a flat half
/// `h` wide bears σ h² L / 3; a hole `c` in radius through one flat's middle over `height` mm (a
/// set screw's) takes σ c³ / (3 h) a millimetre of that away. The flats press in the plane of a
/// bore standing across the layers, along them. A key bears on its seat's side, `t` deep, at the
/// shaft's radius and half that: σ t L (r + t / 2). From the shaft's nominal size, its flats where
/// the bore draws them.
pub(crate) fn keyed_bears(bore: &Bore, depth: f64, hole: Option<(f64, f64)>) -> Option<f64> {
    use crate::bore::Shape;
    let r = bore.size / 2.0;
    let half = |off: f64| (r * r - off * off).max(0.0).sqrt();
    let (n, h) = match bore.shape {
        Shape::Round => return None,
        Shape::D => (1.0, half((if bore.flat > 0.0 { bore.flat } else { Bore::d_flat(bore.size) }) - r)),
        Shape::DoubleD => (2.0, half((if bore.flat > 0.0 { bore.flat } else { 0.7 * bore.size }) / 2.0)),
        Shape::Hex => (6.0, bore.size / (2.0 * 3f64.sqrt())),
        Shape::Square => (4.0, bore.size / 2.0),
        Shape::Keyway => {
            let (_, t) = bore.key();
            return Some(t * depth * (r + t / 2.0));
        }
    };
    if h <= 0.0 {
        return Some(0.0);
    }
    let lost = hole.map_or(0.0, |(c, height)| c.min(h).powi(3) / h * height.min(depth));
    Some((n * h * h * depth - lost).max(0.0) / 3.0)
}

/// The torque a printed shaft `d` across carries along its layers, in units of the plastic's
/// strength (mm³), its shear taken as half that: π d³ / 32.
pub(crate) fn printed_shaft_takes(d: f64) -> f64 {
    std::f64::consts::PI * d.powi(3) / 32.0
}

/// A point on the flat base (z = 0) of a part turned about its axis, for its print face: on +X,
/// midway between a hole of radius `inner` (0: none) and the solid's edge at radius `outer`.
pub(crate) fn on_base(inner: f64, outer: f64) -> V3 {
    [(inner + outer) / 2.0, 0.0, 0.0]
}

/// How far a bore reaches from the part's axis: 0 for none.
pub(crate) fn bore_reach(bore: &Bore) -> f64 {
    if bore.is_some() {
        bore.reach()
    } else {
        0.0
    }
}

/// The sections of OmiGears' README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omigears#", $anchor)
        };
    }
    pub const FORMS: &str = section!("what-every-form-has");
    // Edit gear's field links to `editing-a-gear` (`crate::EDIT`'s anchor).
    pub const SPUR: &str = section!("spur-helical-and-herringbone-gears");
    pub const RINGS: &str = section!("internal-gears-racks-and-planetary-sets");
    pub const BEVEL: &str = section!("bevel-and-hypoid-gears");
    pub const WORM: &str = section!("worms-and-worm-wheels");
    pub const CYCLOIDAL: &str = section!("cycloidal-gears");
    pub const GEARBOX: &str = section!("planetary-gearbox-planetary-gearbox");
    pub const TRAIN: &str = section!("gear-train-gear-train");
    pub const REDUCER: &str = section!("cycloidal-reducer-cycloidal-reducer");
    pub const PULLEYS: &str = section!("pulleys-and-sprockets");
    pub const RATCHET: &str = section!("ratchet-and-geneva-drive");
    pub const PRINTING: &str = section!("printing-gears");
}

/// The README section that explains a field the forms share (the fit, the bore, the joints), for
/// the fields omicore declares.
fn shared_link(key: &str) -> Option<&'static str> {
    match key {
        "fit" | "bore" | "bore_shape" | "bore_flat" | "sun_bore" | "sun_bore_shape" | "sun_bore_flat" | "joints" => Some(readme::FORMS),
        "backlash" | "clearance" => Some(readme::PRINTING),
        _ => None,
    }
}

pub(crate) fn entry(name: &'static str, title: &'static str, ribbon: &'static str, job: bool, fields: Vec<Field>) -> Entry {
    let fields = fields
        .into_iter()
        .map(|f| match (f.link, shared_link(f.key)) {
            (None, Some(url)) => f.link(url),
            _ => f,
        })
        .collect();
    Entry { name, title, ribbon, group: group_of(name), icon: icon_of(name), job, read: false, hook: false, fields }
}

/// The ribbon button an entry is listed under: single gears and pairs under Gears; sets,
/// gearboxes and the mechanisms that go with gears under Gear drives.
fn group_of(name: &str) -> &'static str {
    match name {
        "planetary" | "cycloidal-drive" | "sprocket" | "ratchet" | "geneva" | "pulley" | "planetary-gearbox" | "gear-train" | "cycloidal-reducer" => "Gear drives",
        _ => "Gears",
    }
}

fn icon_of(name: &'static str) -> &'static str {
    match name {
        "spur" => "icons/spur.svg",
        "helical" => "icons/helical.svg",
        "herringbone" => "icons/herringbone.svg",
        "internal" => "icons/internal.svg",
        "planetary" => "icons/planetary.svg",
        "rack" => "icons/rack.svg",
        "bevel" => "icons/bevel.svg",
        "hypoid" => "icons/hypoid.svg",
        "worm" => "icons/worm.svg",
        "worm-wheel" => "icons/worm-wheel.svg",
        "cycloidal" => "icons/cycloidal.svg",
        "cycloidal-drive" => "icons/cycloidal-drive.svg",
        "sprocket" => "icons/sprocket.svg",
        "ratchet" => "icons/ratchet.svg",
        "geneva" => "icons/geneva.svg",
        "pulley" => "icons/pulley.svg",
        "planetary-gearbox" => "icons/planetary-gearbox.svg",
        "gear-train" => "icons/gear-train.svg",
        "cycloidal-reducer" => "icons/cycloidal-reducer.svg",
        "edit" => "icons/edit.svg",
        _ => "icons/gears.svg",
    }
}

/// The help of a gear's tooth count.
pub(crate) const TEETH: &str = "How many teeth the gear has; with the module they set its size: pitch diameter = module × teeth. 12 to 60 is usual";
/// The help of an involute gear's module.
pub(crate) const MODULE: &str = "The tooth size in mm: the pitch diameter is module × teeth, and gears mesh only with the same module. 1.5 to 2 prints best";
/// The help of an involute gear's pressure angle.
pub(crate) const PRESSURE_ANGLE: &str = "The flanks' slope in degrees: 20 is standard, and 25 makes stronger teeth. Gears in mesh have the same";
/// The help of a gear's face width.
pub(crate) const FACE_WIDTH: &str = "The gear's width along its axis, in mm; a mate has the same. 6 to 12 × module is usual";

/// Teeth, their size and pressure angle: what every involute gear starts with. A slanted gear's
/// (`normal`) are square to its teeth.
pub(crate) fn tooth_fields(teeth: u32, normal: bool) -> Vec<Field> {
    let mut f = vec![int("teeth", "Teeth", teeth, 6, 150).help(TEETH)];
    let sized = module_fields(if normal {
        num("module", "Normal module (mm)", 2.0, 0.1, 50.0)
            .help("The tooth size in mm, square to the slanted teeth: the pitch diameter is module × teeth / cos(helix angle). Mates have the same. 1.5 to 2 prints best")
    } else {
        num("module", "Module (mm)", 2.0, 0.1, 50.0).help(MODULE)
    });
    f.extend(sized.into_iter().map(|x| if normal && x.key == "tooth_size" { x.help(NORMAL_TOOTH_SIZE) } else { x }));
    f.push(num("pressure_angle", if normal { "Normal pressure angle (°)" } else { "Pressure angle (°)" }, 20.0, 10.0, 35.0).help(PRESSURE_ANGLE));
    f
}

/// The help of a slanted gear's Tooth size: its module and its diametral pitch are normal.
const NORMAL_TOOTH_SIZE: &str = "How the teeth are sized, square to the slanted teeth: by a normal module in mm, or by a normal diametral pitch P (normal module = 25.4 / P), as RC cars' gears are. Across the axis the pitch is P × cos(helix angle) teeth per inch of pitch diameter. Gears in mesh have the same";

/// The Tooth size choice's values that give the module themselves: omicore's tooth sizes
/// ([`crate::gear::TOOTH_SIZES`]), three diametral pitches P and Tamiya's module. A helical or
/// herringbone gear's are normal, square to its teeth, as its module is: its pitch across the axis,
/// teeth per inch of its pitch diameter, is P × cos(helix angle).
const SIZED: [&str; 4] = ["32p", "48p", "64p", "tamiya"];

/// The Tooth size choice, and `module`, which shows while the choice leaves the size to it.
pub(crate) fn module_fields(module: Field) -> Vec<Field> {
    // Every form shares the options: a pitch is square to the teeth, which on straight teeth is
    // across the axis too.
    const SIZES: [Opt; 5] = [
        opt("module", "Module").tip("The module typed below, in mm").image("pictures/tooth-module.png"),
        opt("32p", "32P (module 0.794)").tip("32 teeth per inch of pitch diameter, square to the teeth when they slant: coarse RC car gears").image("pictures/tooth-32p.png"),
        opt("48p", "48P (module 0.529)").tip("48 teeth per inch of pitch diameter, square to the teeth when they slant: most RC cars' pinions and spurs").image("pictures/tooth-48p.png"),
        opt("64p", "64P (module 0.397)").tip("64 teeth per inch of pitch diameter, square to the teeth when they slant: fine RC car gears").image("pictures/tooth-64p.png"),
        opt("tamiya", "Tamiya module 0.6").tip("The 0.6 module of Tamiya's pinions and spur gears").image("pictures/tooth-tamiya.png"),
    ];
    vec![
        choice("tooth_size", "Tooth size", "module", &SIZES)
            .help("How the teeth are sized: by a module in mm, or by a diametral pitch P, teeth per inch of pitch diameter (module = 25.4 / P), as RC cars' gears are. Gears in mesh have the same"),
        // Shown unless a size is chosen, so that a script that gives the module alone keeps it.
        module.when(When::NoneOf("tooth_size", &SIZED)),
    ]
}

/// The module the inputs give: typed, or the one the Tooth size chosen stands for.
pub(crate) fn module_of(p: &Params) -> f64 {
    crate::gear::tooth_size(p.choice("tooth_size")).map_or_else(|| p.num("module"), |s| s.module)
}

/// The diametral pitch the inputs give the teeth as, if any.
pub(crate) fn diametral_pitch(p: &Params) -> Option<u32> {
    crate::gear::tooth_size(p.choice("tooth_size")).and_then(|s| s.diametral_pitch)
}

/// The teeth's size in a part's name: the module, `m2`, or the pitch it was given as, `48P`.
pub(crate) fn size_tag(p: &Params, module: f64) -> String {
    diametral_pitch(p).map_or_else(|| format!("m{module}"), |dp| format!("{dp}P"))
}

/// A helical gear's hand, drawn as a helical gear; and a herringbone gear's, the hand of its upper
/// half, drawn as a herringbone gear.
pub(crate) const HANDS: [Opt; 2] = [
    opt("right", "Right hand").icon("icons/hand-right.svg").image("pictures/hand-right.png"),
    opt("left", "Left hand").icon("icons/hand-left.svg").image("pictures/hand-left.png"),
];
pub(crate) const HERRINGBONE_HANDS: [Opt; 2] = [
    opt("right", "Right hand").icon("icons/hand-right.svg").image("pictures/herringbone-right.png"),
    opt("left", "Left hand").icon("icons/hand-left.svg").image("pictures/herringbone-left.png"),
];

pub(crate) fn hand_field(title: &'static str, default: &'static str, help: &'static str, options: &[Opt]) -> Field {
    choice("hand", title, default, options).help(help)
}

/// The Tooth modifications section. `shift` leaves out profile shift for sets placed at standard
/// centre distances.
pub(crate) fn mods_fields(shift: bool, show: Option<When>) -> Vec<Field> {
    let mut fields = Vec::new();
    if shift {
        fields.push(
            num("profile_shift", "Profile shift x", 0.0, -0.6, 1.2)
                .help("Moves the teeth out by x × module. 0 is standard; a positive shift thickens the root and avoids undercut on few teeth: (17 − teeth) / 17 at 20°")
                .link(readme::SPUR),
        );
    }
    fields.push(
        num("root_fillet", "Root fillet (× module)", 0.3, 0.0, 0.6)
            .help("The radius rounding each tooth's foot, × module: a larger one makes stronger teeth. 0.25 to 0.38; one too large for the space is drawn as large as fits")
            .link(readme::SPUR),
    );
    fields.push(
        num("tip_relief", "Tip relief (mm)", 0.0, 0.0, 5.0).help("Taken off each flank at the tip, in mm, so teeth enter the mesh without a knock. 0: none; about 0.02 × module").link(readme::SPUR),
    );
    fields.push(
        num("relief_length", "Relief length (fraction of the addendum)", 0.5, 0.0, 1.0)
            .help("How far down the flank the tip relief runs, as a fraction of the addendum, the tooth above the pitch circle. 0.5 is usual")
            .when(When::NonZero("tip_relief")),
    );
    let mut fields: Vec<Field> = fields
        .into_iter()
        .map(|f| match &show {
            Some(when) => f.when(when.clone()),
            None => f,
        })
        .collect();
    fields[0] = fields[0].clone().section("Tooth modifications");
    fields
}

/// The Placement section: the plane the part lies on, and for a set whether its parts are joined
/// so that they turn together (`joints` says when the set has more than one part).
pub(crate) fn place_fields(joints: Option<Option<When>>) -> Vec<Field> {
    const PLANES: [Opt; 3] = [
        opt("XY", "XY (axis along Z)").image("pictures/plane-xy.png"),
        opt("XZ", "XZ (axis along Y)").image("pictures/plane-xz.png"),
        opt("YZ", "YZ (axis along X)").image("pictures/plane-yz.png"),
    ];
    let mut fields = vec![choice("plane", "Plane", "XY", &PLANES)
        .help("The plane the part lies on, its axis square to it; XY lays it flat. Each part is a component: move or join it afterwards as any other")
        .section("Placement")];
    if let Some(when) = joints {
        let field = flag("joints", "Joints: the parts turn together", true)
            .help("A revolute joint for each part and a gear coupling between them, so driving one turns the others. Clear it to place the parts only");
        fields.push(match when {
            Some(when) => field.when(when),
            None => field,
        });
    }
    fields
}

/// The Fit section of a cycloidal disc, whose backlash is the room between its lobes and the pins.
pub(crate) fn disc_fit_fields() -> Vec<Field> {
    fit_fields(Some("Gap between disc and pins (mm)"))
        .into_iter()
        .map(|f| if f.key == "backlash" { f.help("The room left between the disc's lobes and the pins, in mm, so the disc runs freely. 0.1 suits most printers") } else { f })
        .collect()
}

/// What the design's printer (its profile's nozzle and line) makes of teeth of this module whose
/// tips are `tip_land` mm wide: notes for the reply of a gear that is to be printed. A module under
/// 2.5 nozzles (1 on a 0.4 mm nozzle) is small for it; tips narrower than one of its lines (0.42 mm
/// on a 0.4 mm nozzle) print rounded or not at all, and OmiPrint's check finds them a wall too thin.
pub(crate) fn print_notes(module: f64, tip_land: f64, printer: &omicore::settings::Printer) -> Vec<String> {
    let (nozzle, line) = (printer.nozzle, printer.line);
    let mut notes = Vec::new();
    if module < 2.5 * nozzle - 1e-9 {
        notes.push(format!(
            "module {module} is small for a {nozzle} mm nozzle: {} or more prints cleanly, 1.5 to 2 best (or use a printer profile with a finer nozzle)",
            round(2.5 * nozzle)
        ));
    }
    if tip_land > 0.0 && tip_land < line - 1e-9 {
        notes.push(format!(
            "the teeth's tips are {tip_land:.2} mm wide, less than one printed line of the printer profile ({line:.2} mm, a {nozzle} mm nozzle), so they print rounded or not at all: a printer profile with a finer nozzle, or a coarser pitch (a larger module), prints them"
        ));
    }
    notes
}

/// Adds `notes` to a reply's `warnings`, once each.
pub(crate) fn warn(out: &mut Value, notes: Vec<String>) {
    let mut all: Vec<Value> = out.get("warnings").and_then(Value::as_array).cloned().unwrap_or_default();
    for note in notes {
        if !all.iter().any(|w| w.as_str() == Some(note.as_str())) {
            all.push(json!(note));
        }
    }
    if !all.is_empty() {
        out["warnings"] = json!(all);
    }
}

/// Micrometre precision keeps the commands short.
pub(crate) fn round(x: f64) -> f64 {
    // `+ 0.0` turns -0.0 into 0.0.
    (x * 1e6).round() / 1e6 + 0.0
}

pub(crate) fn deg(x: f64) -> String {
    format!("{x:.6} deg")
}

pub(crate) fn hand_name(right: bool) -> &'static str {
    if right {
        "right"
    } else {
        "left"
    }
}

pub(crate) fn hand_tag(right: bool) -> &'static str {
    if right {
        "RH"
    } else {
        "LH"
    }
}

/// The part being built gets its body: `pieces` (an outline and its holes) drawn on its base and
/// extruded `height` up. Returns the body.
pub(crate) fn slab(run: &mut Run, name: &str, pieces: &[Piece], height: f64) -> Result<String, Failure> {
    let sketch = run.sketch(&Sketch::of(format!("{name} profile"), Plane::Across(0.0), pieces))?;
    run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(height), "operation": "new", "name": name, "body_name": name}))
}

/// A hub on the face at height `top` of the part being built, round its bore.
pub(crate) fn add_hub(run: &mut Run, name: &str, hub: Option<&Hub>, bore: &Bore, top: f64) -> Result<(), Failure> {
    let Some(hub) = hub else { return Ok(()) };
    let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r: hub.diameter / 2.0 }];
    pieces.extend(bore.outline([0.0, 0.0], 0.0));
    let sketch = run.sketch(&Sketch::of(format!("{name} hub profile"), Plane::Across(top), &pieces))?;
    let body = run.body();
    run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(hub.height), "operation": "join", "targets": [body], "name": format!("{name} hub")}))?;
    Ok(())
}

pub(crate) fn merge(out: &mut Value, extra: Value) {
    if let (Some(o), Value::Object(e)) = (out.as_object_mut(), extra) {
        o.extend(e);
    }
}
