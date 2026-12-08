//! The plugin's commands: each entry's form, and how it builds what the form asks for.

pub mod hub;
pub mod rim;
pub mod tire;
pub mod track;

use crate::section::{lean_for, Class, Section, CLASSES};
use crate::{Failure, Host};
use omicore::grain::{self, Grain, Load};
use omicore::outline::{Piece, P};
use omicore::schema::{choice, flag, num, opt, Entry, Field, Opt, Params, When};
use omicore::settings::{self, Printer, Scale};
use serde_json::{json, Value};

/// Every entry, in the Wheels menu's order.
pub fn all() -> Vec<Entry> {
    vec![rim::rim(), tire::tire(), hub::hub(), track::track()]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Builds what `entry` makes from its inputs. Every input is checked against the form first, then
/// the design's scale and printer profile are read, and every size and combination is checked
/// before the first command that changes the design, so a refused input leaves it as it was.
pub fn build(host: &mut dyn Host, entry: &str, values: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", "unknown entry".into()))?;
    let p = Params::check(&declared, values)?;
    let ctx = Ctx::read(host)?;
    match entry {
        "rim" => rim::build(host, &p, &ctx),
        "tire" => tire::build(host, &p, &ctx),
        "hub" => hub::build(host, &p, &ctx),
        "track" => track::build(host, &p, &ctx),
        _ => Err(Failure::Input("entry", "unknown entry".into())),
    }
}

/// What every entry reads from the design before it plans: the scale, the printer profile, and
/// whether it runs as a dialog's preview.
pub struct Ctx {
    pub scale: Scale,
    pub printer: Printer,
    /// A preview leaves out what it need not show: print faces, joints, vents, the hanging holes'
    /// bridges and a lugged tire's turning.
    pub preview: bool,
}

impl Ctx {
    /// Reads the design's settings (`parameters.list`) and the preview flag (`plugin.preview`).
    pub fn read(host: &mut dyn Host) -> Result<Ctx, Failure> {
        let s = settings::read(host)?;
        let preview = host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool).unwrap_or(false);
        Ok(Ctx { scale: s.scale, printer: s.printer, preview })
    }

    /// A design without settings: 1/10, a P2S, a kept run.
    pub fn defaults() -> Ctx {
        Ctx { scale: Scale::DEFAULT, printer: Printer::default(), preview: false }
    }

    /// How far the parts' downward slopes lean from vertical: 45°, or the overhang limit.
    pub fn lean(&self) -> f64 {
        lean_for(self.printer.overhang)
    }

    /// `z` raised to whole layers.
    pub fn layers(&self, z: f64) -> f64 {
        self.printer.snap_up(z)
    }

    /// The chamfer on edges that lie on the bed: about twice the first layers' spread, 0.3 to
    /// 0.6 mm (the plan, section 4.4, as OmiPower's), so a profile's large elephant's foot never
    /// eats a part's foot or the flat face it prints on.
    pub fn bed_chamfer(&self) -> f64 {
        (2.0 * self.printer.elephant_foot).clamp(0.3, 0.6)
    }

    /// A printed body's grain ([`grain`]), in the profile's material, standing `on` the way the
    /// words say: +Z up as it is drawn, unless `up` says otherwise.
    pub fn grain(&self, on: &str) -> Grain {
        Grain::new(&self.printer.material, on)
    }

    /// `load` on a bore lying in the layers with `wall` round it: sized at three printed lines.
    pub fn walled(&self, load: Load, wall: f64) -> Load {
        load.walled(wall, self.printer.line)
    }

    /// `load`, a hub from `inner` to `outer` twisted about its axis standing across its layers:
    /// sized when, at the profile's share across them, it carries what a printed shaft `shaft` mm
    /// across (the axle or shaft it turns with) carries along them, its section π (ro⁴ − ri⁴) / 2 ro
    /// against the shaft's π r³ / 2, as OmiDrive sizes its hubs.
    pub fn hub_twist(&self, load: Load, inner: f64, outer: f64, shaft: f64) -> Load {
        match self.twist_times(inner, outer, None, shaft) {
            Some(times) if times >= 1.0 => load.sized(format!("across its layers it carries {:.1} times what a printed {} mm shaft carries along them", (times * 10.0).floor() / 10.0, short(shaft))),
            _ => load,
        }
    }

    /// `load`, a hub from `inner` to `outer` slit `slit` wide along its axis, twisted about it
    /// across its layers: an open ring, which carries torque as a flat strip as long as the ring
    /// is round (b, less the slit) and as thick as its wall (t) does, τ b² t² / (3 b + 1.8 t)
    /// (Roark's rectangle, a fraction of the closed ring's), against the printed shaft's π r³ / 2.
    pub fn slit_twist(&self, load: Load, inner: f64, outer: f64, slit: f64, shaft: f64) -> Load {
        match self.twist_times(inner, outer, Some(slit), shaft) {
            Some(times) if times >= 1.0 => load.sized(format!("slit, an open ring: across its layers it carries {:.1} times what a printed {} mm shaft carries along them", (times * 10.0).floor() / 10.0, short(shaft))),
            _ => load,
        }
    }

    /// How many times a printed `shaft`'s torque a hub from `inner` to `outer` carries across its
    /// layers: closed, or open along a `slit` ([`Ctx::hub_twist`], [`Ctx::slit_twist`]). None in a
    /// material whose layers hold as its lines do.
    pub fn twist_times(&self, inner: f64, outer: f64, slit: Option<f64>, shaft: f64) -> Option<f64> {
        let (share, _) = grain::across(&self.printer.material)?;
        let r = shaft / 2.0;
        Some(match slit {
            None => share * (outer.powi(4) - inner.powi(4)) / (outer * r.powi(3)),
            Some(slit) => {
                let (b, t) = (std::f64::consts::PI * (inner + outer) - slit, outer - inner);
                share * (b * b * t * t / (3.0 * b + 1.8 * t)) / (std::f64::consts::PI * r.powi(3) / 2.0)
            }
        })
    }

    /// What every reply says about the settings it was made with.
    pub fn describe(&self) -> Value {
        json!({"scale": format!("1/{}", round(self.scale.n)), "material": self.printer.material, "hole_compensation_mm": self.printer.hole_comp, "overhang_limit_deg": round(self.printer.overhang)})
    }
}

/// The sections of OmiWheels' README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omiwheels#", $anchor)
        };
    }
    pub const CLASSES: &str = section!("classes-and-the-scale");
    pub const RIMS: &str = section!("rims");
    pub const FACES: &str = section!("faces");
    pub const DRIVE: &str = section!("drive-hex-or-pin");
    pub const BEADLOCKS: &str = section!("beadlocks");
    pub const TIRES: &str = section!("tires");
    pub const TREADS: &str = section!("treads");
    pub const INSERTS: &str = section!("inserts");
    pub const HUBS: &str = section!("hubs");
    pub const PRINTING: &str = section!("fits-and-printing");
    pub const TRACKS: &str = section!("tracks");
    pub const TRACK_LINKS: &str = section!("links-and-hinges");
    pub const GROUSERS: &str = section!("grousers-and-guide-horns");
    pub const SPROCKETS: &str = section!("sprocket-idler-and-road-wheels");
    pub const LOOP: &str = section!("the-loop-and-the-tensioner");
}

/// An entry of the Wheels group.
pub(crate) fn entry(name: &'static str, title: &'static str, ribbon: &'static str, fields: Vec<Field>) -> Entry {
    let icon = match name {
        "rim" => "icons/rim.svg",
        "tire" => "icons/tire.svg",
        "track" => "icons/track.svg",
        _ => "icons/hub.svg",
    };
    Entry { name, title, ribbon, group: "Wheels", icon, job: false, read: false, hook: false, fields }
}

/// What each class is, for its option's tooltip.
fn class_tip(key: &str) -> &'static str {
    match key {
        "touring" => "1/10 on-road: 52 across the lips, a 12 mm hex; tires 64 across and 26 wide",
        "crawler" => "1/10 trail and crawler: 48.3 on the seat (1.9 in), 26.5 wide, a 12 mm hex; tall tires",
        "buggy" => "1/10 off-road: 55.9 on the seat (2.2 in), 30 wide, a 12 mm hex; 85 mm tires",
        "truck" => "1/10 stadium and monster trucks: 71.1 on the seat (2.8 in), a 12 mm hex",
        "buggy8" => "1/8 buggies: 83.8 on the seat (3.3 in), a 17 mm hex",
        "monster" => "1/8 monster trucks and truggies: 96.5 on the seat (3.8 in), a 17 mm hex",
        "micro" => "1/24 micro crawlers: 25.4 on the seat (1.0 in), a 7 mm hex",
        _ => "",
    }
}

/// The Rim section the rim and the tire share: which rim, and what holds the tire's outer bead.
/// The tire's form asks the same, so a tire and the rim it is made for fit each other.
pub(crate) fn rim_fields(section: &'static str) -> Vec<Field> {
    let mut classes: Vec<Opt> = vec![opt("scale", "From the scale").tip("A 1/10 buggy wheel (2.2 in) at the design's scale, omi_scale: 55.9 on the seat at 1/10, 23.3 at 1/24, 69.9 at 1/8")];
    classes.extend(CLASSES.iter().map(|c| opt(c.key, c.title).tip(class_tip(c.key))));
    const BEADLOCK: [Opt; 2] = [
        opt("none", "None").tip("The tire's beads sit between a lip and a ridge on each side: it stretches over the lips to go on").image("pictures/beadlock-none.png"),
        opt("ring", "Screwed ring").tip("The outer lip is a ring screwed to the rim's face: the tire slides on, and the ring clamps its outer bead").image("pictures/beadlock-ring.png"),
    ];
    vec![
        choice("class", "Class", "scale", &classes)
            .help("The kind of wheel, which sets each size left at 0: the bead seat, width, lips and hex. From the scale: a 1/10 buggy wheel at the design's scale; the others are real RC classes at their real sizes, so bought tires and hexes fit")
            .link(readme::CLASSES)
            .section(section),
        num("bead", "Bead seat Ø (mm, 0 = from the class)", 0.0, 0.0, 200.0)
            .help("The diameter the tire's bead sits on, which names the wheel: 2.2 in is 55.9 mm, 1.9 in 48.3. 0: the class's")
            .link(readme::CLASSES),
        num("width", "Rim width (mm, 0 = from the class)", 0.0, 0.0, 150.0)
            .help("The rim's width from its outer face to its inner face, in mm, without a beadlock ring. 0: the class's, 30 for a 2.2 in buggy"),
        choice("beadlock", "Beadlock", "none", &BEADLOCK)
            .help("What holds the tire's outer bead. A screwed ring clamps it, so the tire needs no glue and comes off again")
            .link(readme::BEADLOCKS),
    ]
}

/// The rim's section from the shared Rim fields: the class's sizes, or those typed. A width left
/// at 0 fits on any printer ([`Class::section`]), so only a width typed can be refused.
pub fn section_of(p: &Params, ctx: &Ctx) -> Result<(Class, Section), Failure> {
    let class = Class::of(p.choice("class"), ctx.scale);
    let bead = if p.num("bead") > 0.0 { p.num("bead") } else { class.bead };
    if bead < 12.0 {
        return Err(Failure::Input("bead", format!("is {bead} mm; a rim needs a bead seat of at least 12 mm")));
    }
    let sec = class.section(bead, p.num("width"), p.choice("beadlock") == "ring", &ctx.printer);
    sec.check().map_err(|why| Failure::Input("width", why))?;
    Ok((class, sec))
}

/// What a reply says when the rim's width, left at 0, is wider than its class's: this printer
/// needs more room for the lips, seats and ridges. None otherwise.
pub(crate) fn widened(p: &Params, class: &Class, sec: &Section) -> Option<String> {
    (p.num("width") <= 0.0 && sec.width > class.width + 1e-9).then(|| {
        format!(
            "the class's rim is {} mm wide, and on this printer its lips, bead seats and ridges need {:.2} (slopes leaning {:.1}°, lips {} mm thick): it is made {} wide",
            short(class.width),
            sec.least_width(),
            sec.lean.to_degrees(),
            short(sec.lip_t),
            short(sec.width)
        )
    })
}

/// The tread's choices, each drawn on a tire.
pub(crate) const TREADS: [Opt; 5] = [
    opt("slick", "Slick").tip("No tread: the most rubber on the road, for carpet and asphalt").image("pictures/tread-slick.png"),
    opt("ribs", "Ribs").tip("Ribs round the tire: on-road grip, and they steer straight").image("pictures/tread-ribs.png"),
    opt("blocks", "Blocks").tip("Staggered diamond blocks: all-round off-road grip, the buggy tire").image("pictures/tread-blocks.png"),
    opt("chevrons", "Chevrons").tip("V-shaped bars across the tread, the point leading: grip in loose dirt, and they clear themselves").image("pictures/tread-chevrons.png"),
    opt("crawler", "Crawler lugs").tip("Tall lugs from each side, staggered: bite on rocks and roots, for crawlers").image("pictures/tread-crawler.png"),
];

/// The insert's choices. `printed` was the default before the chambered tire, and stays, as do
/// the others, so a script or a recorded part that names one builds as it did.
pub(crate) const INSERTS: [Opt; 4] = [
    opt("webs", "None: chambers and spokes").tip("The lightest tire: closed round the rim, its thin walls whole printed lines, hollow inside with pointed-arch chambers that print without support and spokes that carry the load. Needs no insert").image("pictures/insert-webs.png"),
    opt("printed", "Printed insert").tip("The tire is hollow, and a TPU ring printed with one wall and 4 to 6 % gyroid fills it, as foam does. Heavier than the chambered tire").image("pictures/insert-printed.png"),
    opt("foam", "Foam insert").tip("The tire is hollow for a bought foam insert: the reply gives its size").image("pictures/insert-foam.png"),
    opt("solid", "Solid").tip("A solid tire: its core is the slicer's infill, 8 to 15 % gyroid. For tires too small for chambers").image("pictures/insert-solid.png"),
];

/// The chambered tire's spokes: how firm it is.
pub(crate) const SPOKES: [Opt; 4] = [
    opt("none", "None: air").tip("No spokes: the sidewalls, the rings and the arches alone hold the tread up. The softest"),
    opt("soft", "Soft").tip("Few spokes, two lines thick: about one every 1.6 times the tire's section height round the tread"),
    opt("medium", "Medium").tip("Spokes two lines thick, about one every section height round the tread"),
    opt("firm", "Firm").tip("Spokes three lines thick, about one every 0.6 section heights: for heavy cars and rock crawling"),
];

pub(crate) fn tread_field() -> Field {
    choice("tread", "Tread", "blocks", &TREADS)
        .help("The pattern of lugs round the tire. Every lug's underside leans 45°, or is pointed, so the tire prints on its side without support")
        .link(readme::TREADS)
}

pub(crate) fn insert_field() -> Field {
    choice("insert", "Insert", "webs", &INSERTS)
        .help("What fills the tire. None: it is closed round the rim and hollow inside, its chambers' pointed roofs printing without support and its spokes carrying the load, so it needs no insert. Or a printed TPU insert, a bought foam one, or the tire printed solid")
        .link(readme::INSERTS)
}

/// How firm a chambered tire is: its spokes.
pub(crate) fn spokes_field() -> Field {
    choice("firmness", "Firmness: spokes", "medium", &SPOKES)
        .help("The upright walls across the chambers, from the tread band to the beads, that carry the car: more and thicker make the tire firmer. Each is a whole number of printed lines, laid from the beads to the tread in every layer, so the load runs along them")
        .link(readme::INSERTS)
}

/// The hex choice, which the rim's hex drive and the hub share, so the two fit with their defaults.
pub(crate) fn hex_field(help: &'static str) -> Field {
    const HEXES: [Opt; 6] = [
        opt("auto", "Auto").tip("A rim's class's hex. From the scale, and on a hub, the bought hex nearest a 1/10 car's 12 mm: 17 at 1/8, 12 from 1/9 to 1/12, 7 from 1/13 down"),
        opt("7", "7 mm").tip("1/24 micro crawlers: a 4 mm axle, 3 mm thick"),
        opt("12", "12 mm").tip("1/10 cars and trucks: a 5 mm axle, a 2 × 10 pin and an M4 wheel nut"),
        opt("14", "14 mm").tip("Some 1/10 monster trucks"),
        opt("17", "17 mm").tip("1/8 buggies and trucks: an M12 × 1.0 wheel nut"),
        opt("24", "24 mm").tip("Large monster trucks"),
    ];
    choice("hex", "Hex (mm across flats)", "auto", &HEXES).help(help).link(readme::DRIVE)
}

/// The Placement section: the plane the part lies on, and, when it makes several parts, whether
/// they are joined (shown when `when` holds, or always).
pub(crate) fn place_fields(joints: Option<(&'static str, &'static str, Option<When>)>) -> Vec<Field> {
    let mut f = vec![choice("plane", "Plane", "XY", &[opt("XY", "XY (axis along Z)"), opt("XZ", "XZ (axis along Y)"), opt("YZ", "YZ (axis along X)")])
        .help("The plane the part lies on, its axis square to it. XY lays it as it prints, on its face; XZ stands it up as on a car whose axles run along Y")
        .section("Placement")];
    if let Some((title, help, when)) = joints {
        let field = flag("joints", title, true).help(help);
        f.push(match when {
            Some(when) => field.when(when),
            None => field,
        });
    }
    f
}

/// Adds `notes` to a reply's `warnings`, once each.
pub(crate) fn warn(out: &mut Value, notes: &[String]) {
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

/// A length in a name: `55.9`, `30`.
pub(crate) fn short(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// A closed polygon, as a sketch draws it.
pub(crate) fn closed(pts: &[P]) -> Piece {
    omicore::outline::polygon(pts)
}

/// Each point with its coordinates rounded to a micrometre, as the sketch keeps them.
pub(crate) fn tidy(pts: &[P]) -> Vec<P> {
    pts.iter().map(|p| [round(p[0]), round(p[1])]).collect()
}
