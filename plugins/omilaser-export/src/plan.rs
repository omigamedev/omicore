//! The LightBurn layers a file uses and which sketch goes on which: each role on the profile's
//! layer for it (R3.4: cut C02 red, score C01 blue, engrave C00 black, notes T1), the kerf made up
//! once, and a layer of its own for each sketch with settings of its own. A jig's artwork, which
//! is engraved on the parts the jig holds and not on the sheet, goes on a layer of its own,
//! [`ARTWORK`] (C06, cyan), its output off, so the jig is cut first and the artwork engraved by
//! itself once the parts are in it.

use crate::profile::{KerfIn, Layer, Profile, RoleSetting};
use crate::read::{Design, RoleSketch};
use crate::roles::{plain, Role, Setting};

/// How LightBurn runs a layer: a line, a fill, or a tool layer it never outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// `CutSetting type="Cut"`: Line mode.
    Line,
    /// `CutSetting type="Scan"`: Fill mode.
    Fill,
    /// `CutSetting type="Tool"`: T1 and T2.
    Tool,
}

/// The layer a jig's artwork is scored on: C06, cyan in LightBurn's palette, apart from the
/// profile's C00 to C02, the layers OmiLaser's DXF profile adds (C03 green for filled engraving,
/// C07 for cut text) and T1's orange. When the profile has a role on it, the artwork takes the
/// first free layer.
pub const ARTWORK: Layer = Layer(6);

/// One LightBurn layer and its settings.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerPlan {
    pub layer: Layer,
    pub mode: Mode,
    pub name: String,
    /// The role of what goes on it.
    pub role: Role,
    pub setting: RoleSetting,
    /// LightBurn's kerf offset, mm: only on cut layers.
    pub kerf: Option<f64>,
    /// The fill's line interval, mm: only on fill layers.
    pub interval: Option<f64>,
    /// Off for a notes layer the profile put on a layer LightBurn would cut, and for a jig's
    /// artwork, which is engraved once the jig is cut and holds its parts.
    pub output: bool,
    /// A jig's artwork's layer.
    pub artwork: bool,
    /// The order LightBurn runs the layers in, from 0.
    pub priority: u32,
}

/// What decides a sketch's layer.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Key {
    /// Cut lines go with cuts, notes with notes.
    group: Role,
    /// A cut layer with no kerf offset, when the layer makes up the kerf.
    as_drawn: bool,
    setting: Option<Setting>,
    /// A jig's artwork, on a layer of its own.
    artwork: bool,
}

/// The notes' key, which sheet outlines go on too.
const NOTES: Key = Key { group: Role::Note, as_drawn: false, setting: None, artwork: false };

/// The layers a file uses, and each sketch's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub layers: Vec<LayerPlan>,
    keys: Vec<Key>,
}

/// The key of a sketch, of a jig's artwork when `artwork`.
fn key(profile: &Profile, s: &RoleSketch, artwork: bool) -> Key {
    let r = &s.role;
    let group = if r.role.cuts() { Role::Cut } else { r.role };
    // Notes have no settings; with the kerf in the geometry, no cut layer offsets it.
    let setting = if group == Role::Note { None } else { r.setting };
    let as_drawn = group == Role::Cut && profile.kerf_in == KerfIn::Layer && (r.as_drawn || r.role == Role::CutLines);
    // An artwork's notes (its registration targets) are notes like any others.
    let artwork = artwork && matches!(group, Role::Score | Role::Engrave);
    Key { group, as_drawn, setting, artwork }
}

impl Plan {
    /// The layers the sketches of `design` need, with `notes` whether notes (and sheet outlines)
    /// are written; a warning for each sketch that could not have a layer of its own.
    pub fn new(profile: &Profile, design: &Design, parts: &[usize], notes: bool, sheet_outlines: bool, warnings: &mut Vec<String>) -> Plan {
        let mut wanted: Vec<Key> = Vec::new();
        for &i in parts {
            for s in &design.parts[i].sketches {
                let k = key(profile, s, design.is_artwork(i));
                if (k.group != Role::Note || notes) && !s.shapes.is_empty() && !wanted.contains(&k) {
                    wanted.push(k);
                }
            }
        }
        if sheet_outlines && notes && !wanted.contains(&NOTES) {
            wanted.push(NOTES);
        }
        // The order LightBurn runs them in: engraving, scoring, the cuts with no kerf offset and those
        // with settings of their own, the main cut last (parts drop out of the sheet then), a jig's
        // artwork (its output off: engraved by itself, on the parts in the cut jig), notes after.
        let rank = |k: &Key| -> (u32, u32, u32, u64, u64, u32) {
            let group = match k.group {
                _ if k.artwork => 3,
                Role::Engrave => 0,
                Role::Score => 1,
                Role::Cut | Role::CutLines => 2,
                Role::Note => 4,
            };
            let main = u32::from(k.setting.is_none() && !k.as_drawn);
            let (p, sp, n) = k.setting.map_or((0, 0, 0), |s| (s.power.to_bits(), s.speed.to_bits(), s.passes));
            // In a group the profile's own layer goes first, except for cuts, where it goes last;
            // the artwork's scoring before its engraving.
            let order = match group {
                2 => main,
                3 => 2 * u32::from(k.group == Role::Engrave) + 1 - main,
                _ => 1 - main,
            };
            (group, order, u32::from(k.as_drawn), p, sp, n)
        };
        wanted.sort_by_key(rank);
        let base: Vec<Layer> = [Role::Cut, Role::Score, Role::Engrave, Role::Note].iter().map(|r| profile.layer(*r)).collect();
        // The artwork's scoring on its layer, unless the profile has a role there: then on the
        // first free one, as its other layers (its engraving, settings of its own) are.
        let artwork_scored = wanted.iter().any(|k| k.artwork && k.group == Role::Score && k.setting.is_none());
        let artwork_layer = (artwork_scored && !base.contains(&ARTWORK)).then_some(ARTWORK);
        let mut free = (0..30).map(Layer).filter(|l| !base.contains(l) && Some(*l) != artwork_layer);
        let mut plan = Plan::default();
        // The layer notes go on, once the roles have theirs (notes come last).
        let mut notes_on: Option<Layer> = None;
        for k in wanted {
            let own = k.setting.is_some() || k.as_drawn;
            let (layer, like) = if k.group == Role::Note {
                // Notes on a layer a role uses would be cut with it, as a file has one setting for
                // a layer: they go on T1, which LightBurn shows and never cuts.
                let asked = profile.layer(Role::Note);
                let on = *notes_on.get_or_insert_with(|| match plan.layers.iter().find(|l| l.layer == asked) {
                    Some(taken) => {
                        warnings.push(format!(
                            "The design puts notes on {}, the {} layer, where LightBurn would cut them: they went on T1, which it never cuts. Notes belong on T1 or T2",
                            asked.name(),
                            taken.role.title().to_lowercase()
                        ));
                        Layer::T1
                    }
                    None => asked,
                });
                (on, k)
            } else {
                // A key with settings of its own, or an artwork's, takes a free layer (the
                // artwork's scoring its own); when none is left, its role's.
                let main_artwork = k.artwork && k.group == Role::Score && k.setting.is_none();
                let layer = (own || k.artwork).then(|| if main_artwork { artwork_layer.or_else(|| free.next()) } else { free.next() });
                match layer {
                    Some(Some(l)) => (l, k),
                    Some(None) => {
                        let what = if k.artwork { format!("jig's artwork {}", k.group.title().to_lowercase()) } else { k.group.title().to_lowercase() };
                        let with = if own { format!(" with {}", describe_key(&k)) } else { String::new() };
                        warnings.push(format!("LightBurn has no layer left for the {what}{with}: it went on the {} layer", profile.layer(k.group).name()));
                        (profile.layer(k.group), Key { setting: None, as_drawn: false, artwork: false, ..k })
                    }
                    None => (profile.layer(k.group), k),
                }
            };
            plan.keys.push(k);
            plan.layers.push(layer_plan(profile, like, layer));
        }
        // One priority a layer, in the order the layers first come.
        let mut order: Vec<Layer> = Vec::new();
        for l in &plan.layers {
            if !order.contains(&l.layer) {
                order.push(l.layer);
            }
        }
        for l in &mut plan.layers {
            l.priority = order.iter().position(|x| *x == l.layer).unwrap_or(0) as u32;
        }
        if let Some(on) = notes_on.filter(|l| !l.is_tool()) {
            warnings.push(format!("The design's notes layer is {}, which LightBurn would cut: its output was turned off. Notes belong on T1 or T2", on.name()));
        }
        plan
    }

    fn index_of(&self, k: &Key) -> Option<usize> {
        self.keys.iter().position(|x| x == k)
    }

    /// The layer a sketch goes on, a jig's artwork's when `artwork`: `None` for notes when they
    /// are not written.
    pub fn layer_of(&self, profile: &Profile, s: &RoleSketch, artwork: bool) -> Option<&LayerPlan> {
        self.index_of(&key(profile, s, artwork)).map(|i| &self.layers[i])
    }

    /// The layer sheet outlines go on: the notes layer.
    pub fn notes_layer(&self) -> Option<&LayerPlan> {
        self.index_of(&NOTES).map(|i| &self.layers[i])
    }

    /// The layers a jig's artwork is on, when the file has any.
    pub fn artwork_layers(&self) -> Vec<&LayerPlan> {
        self.distinct().into_iter().filter(|l| l.artwork).collect()
    }

    /// Each layer once, in the order LightBurn runs them: the cut settings a file declares.
    pub fn distinct(&self) -> Vec<&LayerPlan> {
        let mut out: Vec<&LayerPlan> = Vec::new();
        for l in &self.layers {
            if !out.iter().any(|o| o.layer == l.layer) {
                out.push(l);
            }
        }
        out
    }
}

/// The layer for `k`, on `layer`.
fn layer_plan(profile: &Profile, k: Key, layer: Layer) -> LayerPlan {
    let role = k.group;
    let mode = match role {
        Role::Engrave => Mode::Fill,
        Role::Note if layer.is_tool() => Mode::Tool,
        _ => Mode::Line,
    };
    let setting = match (role, k.setting) {
        (Role::Note, _) => RoleSetting::default(),
        (_, Some(s)) => RoleSetting { power: Some(s.power), speed: Some(s.speed), passes: Some(s.passes) },
        (_, None) => profile.setting(role),
    };
    let title = match role {
        Role::Score if k.artwork => "Jig artwork".to_string(),
        _ if k.artwork => format!("Jig artwork {}", role.title().to_lowercase()),
        _ => role.title().to_string(),
    };
    let name = match (role, k.setting, k.as_drawn) {
        // Tool layers take no names: LightBurn calls them T1 and T2.
        (Role::Note, _, _) => layer.name(),
        (_, Some(_), _) | (_, None, true) => format!("{title} {}", describe_key(&k)),
        (_, None, false) => title,
    };
    LayerPlan {
        layer,
        mode,
        name,
        role,
        setting,
        kerf: (role == Role::Cut).then(|| if k.as_drawn { 0.0 } else { profile.layer_kerf() }),
        interval: (role == Role::Engrave).then_some(profile.interval).flatten(),
        output: (role != Role::Note || layer.is_tool()) && !k.artwork,
        artwork: k.artwork,
        priority: 0,
    }
}

/// A key's own settings in words: `as drawn`, `40% 30 mm/s 2 passes`.
fn describe_key(k: &Key) -> String {
    let mut words = Vec::new();
    if k.as_drawn {
        words.push("as drawn".to_string());
    }
    if let Some(s) = k.setting {
        words.push(format!("{}% {} mm/s", plain(s.power), plain(s.speed)));
        if s.passes > 1 {
            words.push(format!("{} passes", s.passes));
        }
    }
    words.join(" ")
}

/// A layer's settings in words, for the notes a file carries.
pub fn describe(l: &LayerPlan) -> String {
    let mut words = vec![format!("{} {}", l.layer.name(), l.name)];
    if l.mode == Mode::Tool || (!l.output && !l.artwork) {
        words.push("never cut".into());
        return words.join(": ");
    }
    let s = l.setting;
    let mut set = Vec::new();
    match (s.power, s.speed) {
        (Some(p), Some(v)) => set.push(format!("{}% at {} mm/s", plain(p), plain(v))),
        (Some(p), None) => set.push(format!("{}%, LightBurn's speed", plain(p))),
        (None, Some(v)) => set.push(format!("{} mm/s, LightBurn's power", plain(v))),
        (None, None) => set.push("LightBurn's speed and power".into()),
    }
    if let Some(n) = s.passes.filter(|n| *n > 1) {
        set.push(format!("{n} passes"));
    }
    if let Some(k) = l.kerf.filter(|k| *k != 0.0) {
        set.push(format!("kerf offset {} mm", plain(k)));
    }
    if let Some(i) = l.interval {
        set.push(format!("fill interval {} mm", plain(i)));
    }
    if l.artwork {
        set.push("output off: turn it on, and the jig's layers off, to engrave the parts in the cut jig".into());
    }
    words.push(set.join(", "));
    words.join(": ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Shape;
    use crate::read::{Lying, Part};
    use crate::roles::RoleName;

    fn sketch(part: &str, role: Role, as_drawn: bool, setting: Option<Setting>) -> RoleSketch {
        let r = RoleName { part: part.into(), role, as_drawn, setting };
        RoleSketch { id: 1, name: crate::roles::name(&r), role: r, shapes: vec![Shape::Circle { c: [0.0, 0.0], r: 1.0 }] }
    }

    fn design(sketches: Vec<RoleSketch>) -> Design {
        Design { name: "Test".into(), parts: vec![Part { name: "Deck".into(), component: 1, sketches, placements: vec![Lying::FaceUp(crate::geom::Map::ID, 0.0)] }], ..Design::default() }
    }

    /// `design(sketches)` and a jig's artwork scored, as its second part.
    fn with_artwork(sketches: Vec<RoleSketch>) -> Design {
        let mut d = design(sketches);
        let art = vec![sketch("Engrave jig 2x3 artwork", Role::Score, false, None), sketch("Engrave jig 2x3 artwork", Role::Note, false, None)];
        d.parts.push(Part { name: "Engrave jig 2x3 artwork".into(), component: 2, sketches: art, placements: vec![] });
        d.artwork = vec![crate::read::Artwork { part: 1, jig: None }];
        d
    }

    fn layer_names(p: &Plan) -> Vec<(String, String)> {
        p.layers.iter().map(|l| (l.layer.name(), l.name.clone())).collect()
    }

    #[test]
    fn each_role_on_its_layer_engraving_first_and_the_cut_last() {
        let d = design(vec![sketch("Deck", Role::Cut, false, None), sketch("Deck", Role::Score, false, None), sketch("Deck", Role::Engrave, false, None), sketch("Deck", Role::Note, false, None), sketch("Deck", Role::CutLines, false, None)]);
        let mut w = Vec::new();
        let p = Plan::new(&Profile::default(), &d, &[0], true, false, &mut w);
        assert!(w.is_empty());
        // With the kerf in the geometry, cut lines share the cut layer: it has no offset.
        assert_eq!(layer_names(&p), [("C00", "Engrave"), ("C01", "Score"), ("C02", "Cut"), ("T1", "T1")].map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!(p.layers.iter().map(|l| l.mode).collect::<Vec<_>>(), [Mode::Fill, Mode::Line, Mode::Line, Mode::Tool]);
        assert_eq!((p.layers[2].kerf, p.layers[0].kerf), (Some(0.0), None));
        assert_eq!(p.layers.iter().map(|l| l.priority).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(p.layer_of(&Profile::default(), &d.parts[0].sketches[4], false).unwrap().layer, Layer(2));
        // Without notes, no tool layer.
        assert!(Plan::new(&Profile::default(), &d, &[0], false, true, &mut w).notes_layer().is_none());
    }

    #[test]
    fn the_layer_makes_up_the_kerf_once_and_as_drawn_cuts_go_on_a_layer_of_their_own() {
        let profile = Profile { kerf: Some(0.1), kerf_in: KerfIn::Layer, cut: RoleSetting { power: Some(100.0), speed: Some(3.0), passes: Some(2) }, found: 5, ..Profile::default() };
        let d = design(vec![sketch("Deck", Role::Cut, false, None), sketch("Deck", Role::CutLines, false, None), sketch("Comb", Role::Cut, true, None)]);
        let mut w = Vec::new();
        let p = Plan::new(&profile, &d, &[0], true, false, &mut w);
        assert_eq!(layer_names(&p), [("C03", "Cut as drawn"), ("C02", "Cut")].map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!((p.layers[0].kerf, p.layers[1].kerf), (Some(0.0), Some(0.05)));
        // Both keep the profile's cutting settings.
        assert_eq!(p.layers[0].setting, profile.cut);
        assert_eq!(describe(&p.layers[1]), "C02 Cut: 100% at 3 mm/s, 2 passes, kerf offset 0.05 mm");
    }

    #[test]
    fn a_sketch_with_its_own_settings_gets_a_layer_with_them() {
        let s = |p: f64| Some(Setting { power: p, speed: 30.0, passes: 1 });
        let d = design(vec![sketch("Grid", Role::Engrave, false, s(40.0)), sketch("Grid", Role::Engrave, false, s(20.0)), sketch("Grid", Role::Engrave, false, s(40.0)), sketch("Grid", Role::Cut, false, None)]);
        let mut w = Vec::new();
        let p = Plan::new(&Profile::default(), &d, &[0], true, false, &mut w);
        // Lower powers first; free layers from C03, the profile's own layers left alone.
        assert_eq!(layer_names(&p), [("C03", "Engrave 20% 30 mm/s"), ("C04", "Engrave 40% 30 mm/s"), ("C02", "Cut")].map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!(p.layers[1].setting, RoleSetting { power: Some(40.0), speed: Some(30.0), passes: Some(1) });
        assert_eq!(describe(&p.layers[0]), "C03 Engrave 20% 30 mm/s: 20% at 30 mm/s");
    }

    #[test]
    fn when_lightburns_layers_run_out_the_role_layer_takes_the_rest() {
        let sketches: Vec<RoleSketch> = (1..=30).map(|k| sketch("Grid", Role::Engrave, false, Some(Setting { power: f64::from(k), speed: 30.0, passes: 1 }))).collect();
        let mut w = Vec::new();
        let p = Plan::new(&Profile::default(), &design(sketches), &[0], true, false, &mut w);
        // 27 free layers (C00 to C29 less the profile's C00, C01, C02); the three left go on C00.
        assert_eq!(w.len(), 3, "{w:?}");
        assert!(w[0].contains("no layer left for the engrave with 28% 30 mm/s: it went on the C00 layer"), "{w:?}");
        assert_eq!(p.distinct().len(), 28);
        // C00 takes the profile's own engraving settings, not the last sketch's.
        assert_eq!(p.distinct().iter().find(|l| l.layer == Layer(0)).unwrap().setting, RoleSetting::default());
        assert!(p.distinct().iter().all(|l| !l.layer.is_tool()));
    }

    #[test]
    fn notes_on_a_layer_a_role_uses_go_on_t1() {
        // The notes' layer is C02, the cut's: a file holds one setting for C02, which would cut them.
        let profile = Profile { layers: [Layer(2), Layer(1), Layer(0), Layer(2)], found: 1, ..Profile::default() };
        let d = design(vec![sketch("Deck", Role::Cut, false, None), sketch("Deck", Role::Note, false, None)]);
        let mut w = Vec::new();
        let p = Plan::new(&profile, &d, &[0], true, true, &mut w);
        assert_eq!(layer_names(&p), [("C02", "Cut"), ("T1", "T1")].map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!((p.layers[1].mode, p.layers[1].output), (Mode::Tool, true));
        assert_eq!((p.distinct().len(), p.notes_layer().map(|l| l.layer)), (2, Some(Layer::T1)));
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].contains("notes on C02, the cut layer, where LightBurn would cut them: they went on T1"), "{w:?}");
        // On the engrave layer of a design that engraves nothing, they stay, and are never output.
        let profile = Profile { layers: [Layer(2), Layer(1), Layer(0), Layer(0)], ..profile };
        let mut w = Vec::new();
        let p = Plan::new(&profile, &d, &[0], true, true, &mut w);
        assert_eq!((p.layers[1].layer, p.layers[1].output), (Layer(0), false));
        assert!(w.len() == 1 && w[0].contains("notes layer is C00, which LightBurn would cut: its output was turned off"), "{w:?}");
    }

    #[test]
    fn a_jigs_artwork_is_scored_on_a_layer_of_its_own_its_output_off() {
        let d = with_artwork(vec![sketch("Deck", Role::Cut, false, None), sketch("Deck", Role::Score, false, None), sketch("Deck", Role::Note, false, None)]);
        let mut w = Vec::new();
        let p = Plan::new(&Profile::default(), &d, &[0, 1], true, false, &mut w);
        assert!(w.is_empty(), "{w:?}");
        // After the cut, before the notes: C06, cyan, named for what it is, never output until the
        // user turns it on. The artwork's notes are notes.
        assert_eq!(layer_names(&p), [("C01", "Score"), ("C02", "Cut"), ("C06", "Jig artwork"), ("T1", "T1")].map(|(a, b)| (a.to_string(), b.to_string())));
        let art = &p.layers[2];
        assert_eq!((art.mode, art.output, art.artwork, art.priority, art.layer.colour()), (Mode::Line, false, true, 2, "#00E0E0"));
        // The profile's scoring settings, for the user to suit to the parts' material.
        assert_eq!(art.setting, Profile::default().score);
        assert_eq!(describe(art), "C06 Jig artwork: LightBurn's speed and power, output off: turn it on, and the jig's layers off, to engrave the parts in the cut jig");
        let profile = Profile::default();
        assert_eq!(p.layer_of(&profile, &d.parts[1].sketches[0], true).unwrap().layer, Layer(6));
        assert_eq!(p.layer_of(&profile, &d.parts[1].sketches[1], true).unwrap().layer, Layer::T1);
        assert_eq!(p.artwork_layers().iter().map(|l| l.layer).collect::<Vec<_>>(), [Layer(6)]);
        // The jig's own scoring, its crosshairs, stays on the score layer.
        assert_eq!(p.layer_of(&profile, &d.parts[0].sketches[1], false).unwrap().layer, Layer(1));
    }

    #[test]
    fn the_artwork_keeps_off_a_layer_the_profile_uses_and_sketches_with_settings_keep_off_its() {
        // Four engravings with settings of their own and the artwork: C03, C04, C05 and C07 for the
        // engravings, C06 the artwork's.
        let s = |p: f64| Some(Setting { power: p, speed: 30.0, passes: 1 });
        let grid: Vec<RoleSketch> = [10.0, 20.0, 30.0, 40.0].iter().map(|&p| sketch("Grid", Role::Engrave, false, s(p))).collect();
        let mut w = Vec::new();
        let p = Plan::new(&Profile::default(), &with_artwork(grid.clone()), &[0, 1], false, false, &mut w);
        assert_eq!(p.layers.iter().map(|l| l.layer.0).collect::<Vec<_>>(), [3, 4, 5, 7, 6]);
        // Without artwork, the engravings take C06 as before.
        let p = Plan::new(&Profile::default(), &design(grid), &[0], false, false, &mut w);
        assert_eq!(p.layers.iter().map(|l| l.layer.0).collect::<Vec<_>>(), [3, 4, 5, 6]);
        // A profile that scores on C06: the artwork takes the first free layer.
        let profile = Profile { layers: [Layer(2), Layer(6), Layer(0), Layer::T1], found: 1, ..Profile::default() };
        let p = Plan::new(&profile, &with_artwork(vec![sketch("Deck", Role::Score, false, None)]), &[0, 1], false, false, &mut w);
        assert_eq!(layer_names(&p), [("C06", "Score"), ("C01", "Jig artwork")].map(|(a, b)| (a.to_string(), b.to_string())));
        assert!(w.is_empty(), "{w:?}");
    }

    #[test]
    fn notes_on_a_layer_lightburn_cuts_are_turned_off() {
        let profile = Profile { layers: [Layer(2), Layer(1), Layer(0), Layer(5)], found: 1, ..Profile::default() };
        let mut w = Vec::new();
        let p = Plan::new(&profile, &design(vec![sketch("Deck", Role::Note, false, None)]), &[0], true, false, &mut w);
        assert_eq!((p.layers[0].layer, p.layers[0].mode, p.layers[0].output), (Layer(5), Mode::Line, false));
        assert!(w[0].contains("C05, which LightBurn would cut"), "{w:?}");
    }
}
