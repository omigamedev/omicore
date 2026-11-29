//! The casting materials OmiMold offers, from Smooth-On's product pages and technical bulletins
//! (issue #45), what each needs of the mould it is cast in, and how much of each to mix. Pure data
//! and functions, no host calls, so it is tested natively.
//!
//! Each material names the page its numbers come from. "The notes" are
//! `docs/research/notes/Fasteners splitting molds and laser/resin_molding.md`, which fetched the
//! pages of the materials it tabulates (section 13); VytaFlex 30, 40 and 60, which the notes could
//! not fetch, were read on Smooth-On's pages on 2026-11-29. A rule no source gave is marked
//! *inferred*, as the notes mark it.
//!
//! Only the density is needed for a mass: Smooth-On's specific volume (cubic inches a pound) is
//! 27.68 / the density in g/cm³.

/// What a casting material is: it decides what it needs of its mould.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Addition-cure (platinum) silicone rubber: Mold Star, Dragon Skin.
    PlatinumSilicone,
    /// Condensation-cure (tin) silicone rubber: OOMOO.
    TinSilicone,
    /// Urethane rubber: VytaFlex.
    UrethaneRubber,
    /// Rigid urethane plastic: Smooth-Cast.
    UrethanePlastic,
    /// Casting epoxy: EpoxAcast.
    Epoxy,
    /// A material from its maker's sheet, typed in.
    Custom,
}

impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Family::PlatinumSilicone => "platinum silicone",
            Family::TinSilicone => "tin silicone",
            Family::UrethaneRubber => "urethane rubber",
            Family::UrethanePlastic => "urethane plastic",
            Family::Epoxy => "casting epoxy",
            Family::Custom => "custom material",
        }
    }

    pub fn is_silicone(self) -> bool {
        matches!(self, Family::PlatinumSilicone | Family::TinSilicone)
    }

    /// Rigid once cured: it needs draft to leave a rigid mould.
    pub fn is_rigid(self) -> bool {
        matches!(self, Family::UrethanePlastic | Family::Epoxy)
    }
}

/// How a material is freed of air before it is poured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Degas {
    /// Vacuum at 29 inHg (1 bar) until it rises, breaks and falls: its maker asks for it.
    Vacuum,
    /// Vacuum helps but is not needed.
    VacuumOptional,
    /// Not needed.
    NotNeeded,
    /// Too fast to vacuum: cure it in a pressure pot at 60 psi (4.2 kg/cm²).
    Pressure,
    /// Never vacuum it.
    Never,
}

/// How much a material shrinks as it cures, inches per inch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shrink {
    /// Its maker gives a figure.
    Is(f64),
    /// Its maker gives only "less than": too little to make up.
    Below(f64),
}

impl Shrink {
    /// The share to make up by growing the cavity: none when the maker gives only a bound.
    pub fn to_make_up(self) -> f64 {
        match self {
            Shrink::Is(s) => s,
            Shrink::Below(_) => 0.0,
        }
    }

    pub fn describe(self) -> String {
        match self {
            Shrink::Is(s) => format!("{s} in/in ({:.2} %)", s * 100.0),
            Shrink::Below(s) => format!("under {s} in/in"),
        }
    }
}

/// A warm cure or post-cure its maker gives: the temperature, and what it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heat {
    pub celsius: f64,
    pub what: &'static str,
}

/// A casting material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Casting {
    /// The form's value: `vytaflex30`.
    pub key: &'static str,
    pub name: &'static str,
    pub family: Family,
    /// Parts A and B by volume; `None` when it must be weighed.
    pub by_volume: Option<(f64, f64)>,
    /// Parts A and B by weight.
    pub by_weight: (f64, f64),
    /// The mixed density, g/cm³ (specific gravity).
    pub density: f64,
    /// Pot life, minutes.
    pub pot_life: f64,
    /// Cure (demould) time, hours.
    pub cure: f64,
    /// Shore hardness: `30A`, `70D`.
    pub hardness: &'static str,
    pub shrink: Shrink,
    /// Mixed viscosity, cps.
    pub viscosity: f64,
    pub degas: Degas,
    /// Its warm cure or post-cure, when its maker gives one.
    pub heat: Option<Heat>,
    /// The thickest section it may be cast in, mm, when its maker gives one.
    pub thickest: Option<f64>,
    /// Elongation at break, %, when known.
    pub elongation: Option<f64>,
    /// The page its numbers come from.
    pub source: &'static str,
}

/// A row of the material table, one argument a column.
#[allow(clippy::too_many_arguments)]
const fn casting(
    key: &'static str,
    name: &'static str,
    family: Family,
    by_volume: Option<(f64, f64)>,
    by_weight: (f64, f64),
    density: f64,
    pot_life: f64,
    cure: f64,
    hardness: &'static str,
    shrink: Shrink,
    viscosity: f64,
    degas: Degas,
) -> Casting {
    Casting { key, name, family, by_volume, by_weight, density, pot_life, cure, hardness, shrink, viscosity, degas, heat: None, thickest: None, elongation: None, source: "" }
}

impl Casting {
    const fn from(mut self, source: &'static str) -> Casting {
        self.source = source;
        self
    }

    const fn heated(mut self, celsius: f64, what: &'static str) -> Casting {
        self.heat = Some(Heat { celsius, what });
        self
    }

    const fn stretching(mut self, elongation: f64) -> Casting {
        self.elongation = Some(elongation);
        self
    }

    const fn at_most(mut self, mm: f64) -> Casting {
        self.thickest = Some(mm);
        self
    }

    /// Smooth-On's specific volume, cubic inches a pound: 27.68 / the density.
    pub fn specific_volume(&self) -> f64 {
        IN3_PER_LB_AT_1 / self.density
    }

    /// The thinnest section it fills and cures well in, mm (*inferred*: the notes, section 16, give
    /// 1 to 1.5 mm for urethane plastics, and 1.5 to 2 mm for a tire's carcass in urethane rubber;
    /// silicone wants more).
    pub fn thinnest(&self) -> f64 {
        match self.family {
            Family::UrethanePlastic | Family::Epoxy => 1.0,
            Family::UrethaneRubber | Family::Custom => 1.5,
            Family::PlatinumSilicone | Family::TinSilicone => 2.0,
        }
    }

    /// The least draft a face needs to leave a rigid printed mould, degrees, and the draft that
    /// warns (the notes, section 2, *inferred*): rigid castings fail below 1° and want 3°, flexible
    /// ones come out of square walls.
    pub fn draft(&self) -> (f64, f64) {
        if self.family.is_rigid() {
            (1.0, 3.0)
        } else {
            (0.0, 1.0)
        }
    }
}

/// 453.6 g a pound / 16.387 cm³ a cubic inch: a specific volume at a density of 1 g/cm³.
pub const IN3_PER_LB_AT_1: f64 = 27.68;

const DRAGON_SKIN: &str = "https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf";

/// The table: silicones, urethane rubbers, urethane plastics and an epoxy, as the plan lists them
/// (R3.3). Mix, density, pot life, cure, hardness, shrinkage and viscosity are the makers'.
pub const CASTINGS: [Casting; 13] = [
    casting("moldstar15", "Mold Star 15 Slow", Family::PlatinumSilicone, Some((1.0, 1.0)), (1.0, 1.0), 1.18, 50.0, 4.0, "15A", Shrink::Below(0.001), 12500.0, Degas::VacuumOptional)
        .heated(60.0, "a warm cure: ½ in demolds in about 10 min at 60 °C")
        .stretching(440.0)
        .from("https://www.smooth-on.com/products/mold-star-15-slow/"),
    casting("dragonskin10", "Dragon Skin 10 Medium", Family::PlatinumSilicone, Some((1.0, 1.0)), (1.0, 1.0), 1.07, 20.0, 5.0, "10A", Shrink::Below(0.001), 23000.0, Degas::Vacuum)
        .heated(80.0, "a post-cure: 2 h at 80 °C, then 1 h at 100 °C")
        .stretching(1000.0)
        .from(DRAGON_SKIN),
    casting("dragonskin20", "Dragon Skin 20", Family::PlatinumSilicone, Some((1.0, 1.0)), (1.0, 1.0), 1.08, 25.0, 4.0, "20A", Shrink::Below(0.001), 20000.0, Degas::Vacuum)
        .heated(80.0, "a post-cure: 2 h at 80 °C, then 1 h at 100 °C")
        .stretching(620.0)
        .from(DRAGON_SKIN),
    casting("dragonskin30", "Dragon Skin 30", Family::PlatinumSilicone, Some((1.0, 1.0)), (1.0, 1.0), 1.08, 45.0, 16.0, "30A", Shrink::Below(0.001), 20000.0, Degas::Vacuum)
        .heated(80.0, "a post-cure: 2 h at 80 °C, then 1 h at 100 °C")
        .stretching(364.0)
        .from(DRAGON_SKIN),
    casting("oomoo30", "OOMOO 30", Family::TinSilicone, Some((1.0, 1.0)), (100.0, 130.0), 1.34, 30.0, 6.0, "30A", Shrink::Is(0.0025), 4250.0, Degas::NotNeeded)
        .heated(65.0, "an optional post-cure: 4 h at 65 °C drives off moisture and alcohol")
        .stretching(250.0)
        .from("https://www.smooth-on.com/products/oomoo-30/"),
    casting("vytaflex20", "VytaFlex 20", Family::UrethaneRubber, Some((1.0, 1.0)), (1.0, 1.0), 1.00, 30.0, 16.0, "20A", Shrink::Below(0.001), 1000.0, Degas::VacuumOptional)
        .heated(65.0, "an optional post-cure: 4 to 8 h at 65 °C")
        .stretching(1000.0)
        .from("https://www.smooth-on.com/products/vytaflex-20/"),
    casting("vytaflex30", "VytaFlex 30", Family::UrethaneRubber, Some((1.0, 1.0)), (1.0, 1.0), 1.02, 30.0, 16.0, "30A", Shrink::Below(0.001), 1800.0, Degas::VacuumOptional)
        .heated(65.0, "an optional post-cure: 4 to 8 h at 65 °C")
        .stretching(1000.0)
        .from("https://www.smooth-on.com/products/vytaflex-30/"),
    casting("vytaflex40", "VytaFlex 40", Family::UrethaneRubber, Some((1.0, 1.0)), (1.0, 1.0), 1.03, 30.0, 16.0, "40A", Shrink::Below(0.001), 2000.0, Degas::VacuumOptional)
        .heated(65.0, "an optional post-cure: 4 to 8 h at 65 °C")
        .from("https://www.smooth-on.com/products/vytaflex-40/"),
    casting("vytaflex60", "VytaFlex 60", Family::UrethaneRubber, Some((1.0, 1.0)), (1.0, 1.0), 1.04, 60.0, 16.0, "60A", Shrink::Below(0.001), 2000.0, Degas::VacuumOptional)
        .heated(65.0, "an optional post-cure: 4 to 8 h at 65 °C")
        .from("https://www.smooth-on.com/products/vytaflex-60/"),
    casting("smoothcast300", "Smooth-Cast 300", Family::UrethanePlastic, Some((1.0, 1.0)), (100.0, 90.0), 1.05, 3.0, 10.0 / 60.0, "70D", Shrink::Is(0.01), 80.0, Degas::Pressure)
        .heated(65.0, "a post-cure: 4 to 6 h at 65 °C")
        .from("https://www.smooth-on.com/products/smooth-cast-300/"),
    casting("smoothcast305", "Smooth-Cast 305", Family::UrethanePlastic, Some((1.0, 1.0)), (100.0, 90.0), 1.05, 7.0, 0.5, "70D", Shrink::Is(0.0065), 80.0, Degas::Pressure)
        .heated(65.0, "a post-cure: 4 to 6 h at 65 °C")
        .from("https://www.smooth-on.com/products/smooth-cast-305/"),
    casting("smoothcast325", "Smooth-Cast 325", Family::UrethanePlastic, Some((1.0, 1.0)), (115.0, 100.0), 1.07, 2.5, 10.0 / 60.0, "72D", Shrink::Is(0.01), 100.0, Degas::Pressure)
        .heated(65.0, "a post-cure: 4 to 6 h at 65 °C")
        .from("https://www.smooth-on.com/products/smooth-cast-325/"),
    casting("epoxacast690", "EpoxAcast 690", Family::Epoxy, None, (100.0, 30.0), 1.10, 300.0, 24.0, "80D", Shrink::Is(0.002), 280.0, Degas::Never)
        .at_most(9.5)
        .from("https://www.smooth-on.com/products/epoxacast-690/"),
];

/// XTC-3D, the coat that seals and smooths a printed master or mould: brushed on in one thin coat,
/// less than 1/64 in (0.4 mm), 2A:1B by volume, 100A:42B by weight; rubbers stick to it, so it is
/// coated with Ease Release 200 or 205 (the notes, section 8).
pub const XTC_3D: &str = "XTC-3D (Smooth-On): one thin coat, under 0.4 mm, 2A:1B by volume; mist Ease Release 200 over it once it has cured";

/// A coat of XTC-3D, mm: what a cavity grows by to keep its size when coated (the notes, section 8).
pub const COAT: f64 = 0.4;

/// The material whose form value is `key`.
pub fn find(key: &str) -> Option<&'static Casting> {
    CASTINGS.iter().find(|c| c.key == key)
}

/// A material from its maker's sheet: its density, its shrinkage (in/in), its mix by weight (B
/// parts to 100 of A) and its pot life. Treated as a urethane rubber's cousin: its sheet decides
/// the rest.
pub fn custom(density: f64, shrink: f64, b_per_100: f64, pot_life: f64) -> Casting {
    Casting {
        key: "custom",
        name: "custom material",
        family: Family::Custom,
        by_volume: None,
        by_weight: (100.0, b_per_100),
        density,
        pot_life,
        cure: 0.0,
        hardness: "",
        shrink: if shrink > 0.0 { Shrink::Is(shrink) } else { Shrink::Below(0.001) },
        viscosity: 0.0,
        degas: Degas::VacuumOptional,
        heat: None,
        thickest: None,
        elongation: None,
        source: "its maker's sheet",
    }
}

/// How much to mix for a pour of `volume` cm³.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mix {
    pub volume_cm3: f64,
    pub mass_g: f64,
    /// Parts A and B by weight, g.
    pub a_g: f64,
    pub b_g: f64,
    /// Parts A and B by volume, mL; `None` for a material that must be weighed.
    pub a_ml: Option<f64>,
    pub b_ml: Option<f64>,
    /// The same pour in Smooth-On's units: pounds, at the specific volume.
    pub lb: f64,
}

/// The cup and stick take some of each batch (*inferred*: the notes, section 15, suggest 10 to 15 %).
pub const WASTE: f64 = 0.10;

/// What to mix for `volume` cm³ of `m`: the mass at its density, split by its weights, and by its
/// volumes when it may be measured so.
pub fn mix(m: &Casting, volume: f64) -> Mix {
    let mass = volume * m.density;
    let (wa, wb) = m.by_weight;
    let (a_ml, b_ml) = match m.by_volume {
        Some((va, vb)) => (Some(volume * va / (va + vb)), Some(volume * vb / (va + vb))),
        None => (None, None),
    };
    Mix { volume_cm3: volume, mass_g: mass, a_g: mass * wa / (wa + wb), b_g: mass * wb / (wa + wb), a_ml, b_ml, lb: volume / CM3_PER_IN3 / m.specific_volume() }
}

/// 16.387 cm³ a cubic inch.
pub const CM3_PER_IN3: f64 = 16.387064;

/// The scale that makes up a shrinkage: 1 / (1 − s) for each step the shape is cast through (the
/// notes, section 7): a part cast in a silicone mould from a printed master shrinks twice.
pub fn shrink_scale(steps: &[f64]) -> f64 {
    steps.iter().map(|s| 1.0 / (1.0 - s)).product()
}

/// What a mould or a master is made of: what the casting touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// A printed thermoplastic, by its name in the printer profile.
    Pla,
    Petg,
    Abs,
    Asa,
    Nylon,
    /// Another print plastic (TPU, PC, …).
    OtherPlastic,
    /// A resin (SLA, DLP) print.
    Resin,
    PlatinumSilicone,
    TinSilicone,
}

impl Surface {
    /// The surface a printer profile's material prints: `PLA`, `PETG`… (omicore's names), or a
    /// resin.
    pub fn printed(material: &str) -> Surface {
        use omicore::hardware::Material;
        let lower = material.to_ascii_lowercase();
        if lower.contains("resin") || lower.contains("sla") {
            return Surface::Resin;
        }
        match Material::from_name(material) {
            Some(Material::Pla) => Surface::Pla,
            Some(Material::Petg) => Surface::Petg,
            Some(Material::Abs) => Surface::Abs,
            Some(Material::Asa) => Surface::Asa,
            Some(Material::Pa | Material::PaFilled) => Surface::Nylon,
            None => Surface::OtherPlastic,
        }
    }

    /// The silicone a mould poured of `c` is made of.
    pub fn silicone(c: &Casting) -> Option<Surface> {
        match c.family {
            Family::PlatinumSilicone => Some(Surface::PlatinumSilicone),
            Family::TinSilicone => Some(Surface::TinSilicone),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Surface::Pla => "PLA",
            Surface::Petg => "PETG",
            Surface::Abs => "ABS",
            Surface::Asa => "ASA",
            Surface::Nylon => "nylon",
            Surface::OtherPlastic => "the printed plastic",
            Surface::Resin => "resin print",
            Surface::PlatinumSilicone => "platinum silicone",
            Surface::TinSilicone => "tin silicone",
        }
    }

    pub fn is_print(self) -> bool {
        !matches!(self, Surface::PlatinumSilicone | Surface::TinSilicone)
    }

    /// The temperature it softens at, °C, and where that comes from: a print's heat deflection,
    /// silicone's service limit.
    pub fn heat_limit(self) -> Option<(f64, &'static str)> {
        match self {
            // Bambu Lab PLA Basic's data sheet: HDT 54 °C at 1.8 MPa (the notes, section 9).
            Surface::Pla => Some((54.0, "HDT, Bambu Lab PLA Basic's data sheet")),
            // The plan's material presets (section 4.4); unverified.
            Surface::Petg => Some((70.0, "about, the plan's PETG preset (unverified)")),
            // Bambu Lab's filament guide (a search snippet in the notes, section 9); unverified.
            Surface::Abs => Some((87.0, "Bambu Lab's filament guide (unverified)")),
            // Bambu Lab ASA's data sheet, HDT at 1.8 MPa (a search snippet in the notes); unverified.
            Surface::Asa => Some((92.0, "HDT, Bambu Lab ASA's data sheet (unverified)")),
            Surface::Nylon => Some((145.0, "about, the plan's PA preset (unverified)")),
            Surface::OtherPlastic | Surface::Resin => None,
            // Dragon Skin's service range reaches 232 °C (its bulletin).
            Surface::PlatinumSilicone | Surface::TinSilicone => Some((200.0, "silicone's service limit")),
        }
    }
}

/// How a casting material and the surface it is cast against go together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    /// They go together; a release helps.
    Fine,
    /// A release agent every pour, or they stick.
    Release,
    /// Sources disagree: cure a test patch first.
    TestPatch,
    /// Seal the surface, then release it.
    Seal,
    /// They don't: the casting won't cure, or spoils the mould.
    No,
}

impl Verdict {
    pub fn name(self) -> &'static str {
        match self {
            Verdict::Fine => "fine",
            Verdict::Release => "release every pour",
            Verdict::TestPatch => "test a patch first",
            Verdict::Seal => "seal, then release",
            Verdict::No => "don't",
        }
    }
}

/// What the report says of one casting against one surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Pairing {
    pub verdict: Verdict,
    /// The release agent, and when.
    pub release: String,
    /// Why, and what to do.
    pub notes: Vec<String>,
    /// What can go wrong: heat past the surface's limit, too little pot life to degas, a thick
    /// exothermic section.
    pub warnings: Vec<String>,
}

/// How `c` goes with the surface `s` it is cast against (the notes, sections 9 to 12 and 18).
pub fn pair(c: &Casting, s: Surface) -> Pairing {
    let mut notes = Vec::new();
    let mut warnings = Vec::new();
    let print = s.is_print();
    let (verdict, release) = match (c.family, s) {
        (Family::PlatinumSilicone, Surface::TinSilicone) => {
            notes.push("tin-cure silicone keeps platinum silicone from curing: never put the two in one chain; pour a tin silicone, or make the mold of platinum silicone".into());
            (Verdict::No, "none helps".to_string())
        }
        (Family::PlatinumSilicone, Surface::PlatinumSilicone) => {
            notes.push("silicone sticks to silicone: brush Ease Release 200, mist it, and let it dry 30 min before every pour".into());
            (Verdict::Release, "Ease Release 200, every pour (silicone sticks to silicone)".to_string())
        }
        (Family::PlatinumSilicone, Surface::Resin) => {
            notes.push("an under-cured resin print keeps platinum silicone tacky: wash it in 91 % IPA and soapy water, cure it under UV for 6 h at least (turning it), seal it with XTC-3D or a clear acrylic coat, then mist Ease Release 200 (Smooth-On's guide to molding UV resin)".into());
            (Verdict::Seal, "Ease Release 200 over the sealer".to_string())
        }
        (Family::PlatinumSilicone, _) => {
            notes.push(format!("sources disagree on {}: Smooth-On lists PLA and PETG prints among frequent causes of tacky platinum silicone, hobby makers find PLA fine. Pour a test patch on a scrap print first; if it stays tacky, seal with {}", s.name(), XTC_3D));
            notes.push("wear vinyl or nitrile gloves: latex keeps platinum silicone from curing, and so do sulfur clays, even sealed".into());
            (Verdict::TestPatch, "a light mist of Ease Release 200 for a smoother finish; a must over a sealer".to_string())
        }
        (Family::TinSilicone, Surface::PlatinumSilicone | Surface::TinSilicone) => {
            notes.push("silicone sticks to silicone: Ease Release 200 before every pour".into());
            (Verdict::Release, "Ease Release 200, every pour (silicone sticks to silicone)".to_string())
        }
        (Family::TinSilicone, _) => {
            notes.push("tin silicone is inhibited only by sulfur clays and latex: a print needs no seal".into());
            (Verdict::Fine, "a light mist of Ease Release 200 helps the finish".to_string())
        }
        (Family::UrethaneRubber | Family::UrethanePlastic, Surface::PlatinumSilicone) => {
            notes.push("silicone releases urethane by itself; Ease Release 200 makes the mold last longer".into());
            (Verdict::Fine, "Ease Release 200, recommended".to_string())
        }
        (Family::UrethaneRubber | Family::UrethanePlastic, Surface::TinSilicone) => {
            notes.push("a fresh tin silicone mold holds moisture and alcohol that spoil urethane: post-cure it 4 h at 65 °C before the first pour (OOMOO 30's sheet)".into());
            (Verdict::Fine, "Ease Release 200, recommended".to_string())
        }
        (Family::UrethaneRubber | Family::UrethanePlastic, _) => {
            notes.push(format!("urethane bonds to {} unless it is released: brush the release on every pour. Smooth-On asks shellac or PVA under the release on thermoplastics, and a sealer on porous resin", s.name()));
            (Verdict::Release, "Universal Mold Release or Ease Release 200, every pour; shellac or PVA under it on a print".to_string())
        }
        (Family::Epoxy, Surface::PlatinumSilicone | Surface::TinSilicone) => {
            notes.push("Ease Release 200 or 205 protects the silicone from the epoxy".into());
            (Verdict::Fine, "Ease Release 200 or 205, recommended".to_string())
        }
        (Family::Epoxy, _) => {
            notes.push(format!("epoxy bonds to {}: release every pour", s.name()));
            (Verdict::Release, "Ease Release 200 or 205, every pour".to_string())
        }
        (Family::Custom, _) => {
            notes.push("check the maker's sheet for what it is inhibited by and what releases it".into());
            (Verdict::Release, "as its maker's sheet says".to_string())
        }
    };
    // Heat: a warm cure past the surface's limit softens it.
    if let (Some(h), Some((limit, from))) = (c.heat, s.heat_limit()) {
        if h.celsius >= limit {
            warnings.push(format!("{} takes {}, which softens {} ({limit:.0} °C, {from}): demold first, then post-cure the casting on its own", c.name, h.what, s.name()));
        }
    }
    // Exotherm: rigid resins heat as they cure.
    if c.family.is_rigid() && print {
        let pla = s == Surface::Pla;
        if pla {
            warnings.push(format!("{} heats as it cures, and PLA bends at 54 °C: print rigid-resin molds in PETG or ASA, or keep every section of the casting thin", c.name));
        }
        if let Some(t) = c.thickest {
            notes.push(format!("{}: at most {t} mm thick in one pour (19 mm with a fan); pour thicker parts in layers", c.name));
        }
    }
    // Pot life against degassing: mixing and a vacuum take 5 to 8 minutes.
    match c.degas {
        Degas::Pressure => notes.push(format!("{} gives {} min to work: no time for a vacuum. Pour it at once and cure the filled mold in a pressure pot at 60 psi (4.2 kg/cm²), or vibrate out the bubbles", c.name, c.pot_life)),
        Degas::Vacuum => notes.push(format!("vacuum {} at 29 inHg until it rises, breaks and falls, then 1 min more; {} min of pot life leaves time", c.name, c.pot_life)),
        Degas::VacuumOptional => notes.push(format!("{}: a vacuum at 29 inHg before pouring is optional; a thin, high pour helps", c.name)),
        Degas::NotNeeded => notes.push(format!("{} needs no vacuum", c.name)),
        Degas::Never => notes.push(format!("never vacuum {}", c.name)),
    }
    if matches!(c.degas, Degas::Vacuum | Degas::VacuumOptional) && c.pot_life < 8.0 {
        warnings.push(format!("{} has {} min of pot life: too little to mix and vacuum it; pressure-cast or vibrate instead", c.name, c.pot_life));
    }
    if c.shrink.to_make_up() >= 0.002 {
        let s = c.shrink.to_make_up();
        notes.push(format!("{} shrinks {:.2} %: a 50 mm part comes out {:.2} mm short unless the cavity is grown by 1 / (1 − s)", c.name, s * 100.0, 50.0 * s));
    }
    Pairing { verdict, release, notes, warnings }
}

/// The safety lines for a material (the notes, section 18).
pub fn safety(c: &Casting) -> Vec<&'static str> {
    let mut out = vec!["work with room-size ventilation, safety glasses and long sleeves"];
    match c.family {
        Family::PlatinumSilicone => out.push("vinyl or nitrile gloves, never latex: latex keeps platinum silicone from curing"),
        Family::TinSilicone => out.push("nitrile gloves; mix by weight on a gram scale"),
        Family::UrethaneRubber | Family::UrethanePlastic => {
            out.push("nitrile gloves; urethanes take up moisture from the air: close the bottles at once");
            out.push("large castings can be hot after they cure: let them cool");
        }
        Family::Epoxy => {
            out.push("nitrile gloves and a respirator; never leave mixed epoxy in the cup: it can overheat");
            out.push("weigh it on a gram scale: never measure EpoxAcast by volume");
        }
        Family::Custom => out.push("follow the maker's safety data sheet"),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(key: &str) -> &'static Casting {
        find(key).unwrap()
    }

    #[test]
    fn the_table_has_every_material_of_the_plan_once_with_its_source() {
        let keys: Vec<&str> = CASTINGS.iter().map(|c| c.key).collect();
        for key in ["moldstar15", "dragonskin10", "dragonskin20", "dragonskin30", "oomoo30", "vytaflex20", "vytaflex30", "vytaflex40", "vytaflex60", "smoothcast300", "smoothcast305", "smoothcast325", "epoxacast690"] {
            assert_eq!(keys.iter().filter(|k| **k == key).count(), 1, "{key}");
        }
        for c in CASTINGS {
            assert!(c.source.starts_with("https://www.smooth-on.com/"), "{}", c.name);
            assert!(c.density > 0.9 && c.density < 1.5 && c.pot_life > 0.0 && c.cure > 0.0, "{}", c.name);
            assert!(c.by_weight.0 > 0.0 && c.by_weight.1 > 0.0, "{}", c.name);
        }
    }

    #[test]
    fn the_specific_volumes_are_smooth_ons() {
        // Smooth-On's published specific volumes, cu in/lb, to their rounding.
        for (key, published) in [("moldstar15", 23.5), ("dragonskin10", 25.8), ("oomoo30", 20.6), ("vytaflex20", 27.7), ("vytaflex30", 27.3), ("vytaflex40", 26.9), ("vytaflex60", 26.6), ("smoothcast300", 26.4), ("smoothcast325", 25.9), ("epoxacast690", 25.0)] {
            let sv = named(key).specific_volume();
            assert!((sv - published).abs() / published < 0.01, "{key}: {sv} against {published}");
        }
    }

    #[test]
    fn a_pour_is_mixed_as_smooth_ons_calculator_has_it() {
        // The notes' worked example (section 15): 55 cm³.
        let m = mix(named("vytaflex20"), 55.0);
        assert!((m.mass_g - 55.0).abs() < 1e-9 && (m.a_g - 27.5).abs() < 1e-9 && (m.b_g - 27.5).abs() < 1e-9);
        let m = mix(named("smoothcast300"), 55.0);
        assert!((m.mass_g - 57.75).abs() < 1e-9);
        assert!((m.a_g - 30.39).abs() < 0.01 && (m.b_g - 27.36).abs() < 0.01, "{m:?}");
        assert_eq!((m.a_ml, m.b_ml), (Some(27.5), Some(27.5)));
        // Smooth-On's calculator: a volume in cubic inches over the specific volume is pounds. 10 cu
        // in of Smooth-Cast 300 at 26.4 cu in/lb is 0.379 lb, 171.8 g; the density gives 172.1 g.
        let m = mix(named("smoothcast300"), 10.0 * CM3_PER_IN3);
        assert!((m.lb - 10.0 / 26.4).abs() / m.lb < 0.005, "{}", m.lb);
        assert!((m.mass_g - 10.0 / 26.4 * 453.592).abs() / m.mass_g < 0.005);
        // OOMOO 30: one to one by volume, 100 to 130 by weight.
        let m = mix(named("oomoo30"), 100.0);
        assert!((m.mass_g - 134.0).abs() < 1e-9 && (m.a_g - 134.0 * 100.0 / 230.0).abs() < 1e-9 && m.a_ml == Some(50.0));
        // EpoxAcast is weighed only.
        let m = mix(named("epoxacast690"), 100.0);
        assert_eq!((m.a_ml, m.b_ml), (None, None));
        assert!((m.a_g - 110.0 * 100.0 / 130.0).abs() < 1e-9);
    }

    #[test]
    fn shrinkage_is_made_up_through_each_step() {
        // Smooth-Cast 300 shrinks 1 %: × 1.0101. Through an OOMOO 30 mould too: × 1.0126.
        assert!((shrink_scale(&[0.01]) - 1.010101).abs() < 1e-6);
        assert!((shrink_scale(&[0.0025, 0.01]) - 1.0126).abs() < 1e-4);
        // Silicones and urethane rubbers shrink too little to make up.
        assert_eq!(named("vytaflex30").shrink.to_make_up(), 0.0);
        assert_eq!(named("smoothcast305").shrink.to_make_up(), 0.0065);
    }

    #[test]
    fn pairings_follow_the_makers() {
        // Platinum silicone on a PLA master: a test patch; on a resin print: seal it; in a tin
        // silicone mould: never.
        assert_eq!(pair(named("moldstar15"), Surface::Pla).verdict, Verdict::TestPatch);
        assert_eq!(pair(named("dragonskin20"), Surface::Resin).verdict, Verdict::Seal);
        assert_eq!(pair(named("dragonskin10"), Surface::TinSilicone).verdict, Verdict::No);
        // Silicone on silicone: release every pour.
        assert_eq!(pair(named("moldstar15"), Surface::PlatinumSilicone).verdict, Verdict::Release);
        assert_eq!(pair(named("oomoo30"), Surface::PlatinumSilicone).verdict, Verdict::Release);
        // Tin silicone on a print is fine.
        assert_eq!(pair(named("oomoo30"), Surface::Petg).verdict, Verdict::Fine);
        // Urethane on a print bonds: release every pour; in silicone it is fine.
        let p = pair(named("vytaflex30"), Surface::Pla);
        assert_eq!(p.verdict, Verdict::Release);
        assert!(p.release.contains("Universal Mold Release"));
        assert_eq!(pair(named("smoothcast300"), Surface::PlatinumSilicone).verdict, Verdict::Fine);
        assert_eq!(pair(named("epoxacast690"), Surface::Asa).verdict, Verdict::Release);
    }

    #[test]
    fn a_warm_cure_past_the_moulds_limit_and_a_thick_hot_resin_warn() {
        // VytaFlex's 65 °C post-cure softens PLA (54 °C), not ASA (92 °C).
        assert!(pair(named("vytaflex30"), Surface::Pla).warnings.iter().any(|w| w.contains("demold first")));
        assert!(!pair(named("vytaflex30"), Surface::Asa).warnings.iter().any(|w| w.contains("demold first")));
        // Smooth-Cast in PLA: it heats as it cures.
        assert!(pair(named("smoothcast300"), Surface::Pla).warnings.iter().any(|w| w.contains("PETG or ASA")));
        // Smooth-Cast has 3 min: a pressure pot, not a vacuum.
        assert!(pair(named("smoothcast300"), Surface::Petg).notes.iter().any(|n| n.contains("pressure pot")));
        // EpoxAcast: at most 9.5 mm, never vacuumed.
        let e = pair(named("epoxacast690"), Surface::Petg);
        assert!(e.notes.iter().any(|n| n.contains("9.5 mm")) && e.notes.iter().any(|n| n.contains("never vacuum")));
        // A fast silicone that must be vacuumed, with too little time to: warned.
        let fast = Casting { pot_life: 4.0, ..*named("dragonskin10") };
        assert!(pair(&fast, Surface::Petg).warnings.iter().any(|w| w.contains("too little to mix")));
    }

    #[test]
    fn a_print_material_is_a_surface() {
        assert_eq!(Surface::printed("PLA"), Surface::Pla);
        assert_eq!(Surface::printed("PETG"), Surface::Petg);
        assert_eq!(Surface::printed("ASA"), Surface::Asa);
        assert_eq!(Surface::printed("PA-CF"), Surface::Nylon);
        assert_eq!(Surface::printed("TPU 95A"), Surface::OtherPlastic);
        assert_eq!(Surface::printed("Resin (SLA)"), Surface::Resin);
        assert_eq!(Surface::silicone(named("oomoo30")), Some(Surface::TinSilicone));
        assert_eq!(Surface::silicone(named("vytaflex30")), None);
    }

    #[test]
    fn a_custom_material_mixes_by_its_sheet() {
        let c = custom(1.1, 0.005, 50.0, 20.0);
        let m = mix(&c, 100.0);
        assert!((m.mass_g - 110.0).abs() < 1e-9 && (m.a_g - 110.0 * 100.0 / 150.0).abs() < 1e-9 && m.a_ml.is_none());
        assert_eq!(c.shrink.to_make_up(), 0.005);
        assert_eq!(custom(1.0, 0.0, 100.0, 30.0).shrink.to_make_up(), 0.0);
        assert_eq!(pair(&c, Surface::Pla).verdict, Verdict::Release);
    }
}
