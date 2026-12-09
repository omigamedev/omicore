//! Parts that stay editable: the record every run leaves in the design, and the `edit` entry that
//! reopens a part's form and changes the part in place.
//!
//! A plugin declares which of its entries are editable ([`Edit`]); that is all it does. Every run
//! of such an entry records what it made in the design's data of the plugin (`storage@0.1`): the
//! entry, its inputs, and its steps in order: the parts (components, their placements and where
//! the run put them), their sketches and features, the joints, the bodies it picked (by the
//! features that made them, so that a pick follows a rename), and, for a run that changed bodies
//! it did not make (cut a body of the user's into pieces, renamed or hid it), how to put those
//! back. The plugin's `edit` entry finds the record of a picked body (through a picked face's
//! feature, the feature that made the body, or the component the body is in) and reopens the
//! entry's form filled with the recorded inputs (`forms@0.1`), the record's key in `op`. Applying
//! the form runs the entry with `op`, and so does a script that gives `op` with the inputs it
//! changes: they are laid over the recorded ones. A reopened form leaves out the recorded picks
//! (SolidCraft checks a pick against the geometry as it is now, which the run itself changed): an
//! edit keeps them unless new ones are picked.
//!
//! An edit runs the entry again through an editor, which turns what the run asks for into changes
//! of what the record has, part by part. The steps a run makes outside any part (holes cut into a
//! body of the user's) are a part of their own, without a component.
//!
//! - A part whose sketches and features are all still there, and are the same kinds in the same
//!   order as the new inputs make, changes in place. A sketch takes the contents of one drawn
//!   afresh (`sketch.replace`, keeping curve ids, so a sweep still finds its path; the fresh ones
//!   go together at the end) and moves to that one's plane when it changed (`sketch.redefine`); a
//!   feature is rebuilt with its new inputs (`timeline.redefine`). A sketch or feature the run asks
//!   for as it did before, but for its name, is left as it is: the record keeps a fingerprint of
//!   each, so that an edit of a part of many sketches stays within a run's 256 host calls. The
//!   timeline keeps its order, and later features keep what they refer to.
//! - A part that now takes other steps (a hole of another kind, a hub added) keeps its component,
//!   and its old steps are deleted and the new ones built. A later feature that referred to the old
//!   ones may need its references picked again: the reply lists those that fail (`failing`).
//! - A part the new inputs no longer make is deleted with its component; one they add is made new.
//! - A run that changed bodies it did not make is remade: what it made goes, the bodies it changed
//!   are put back as they were (their names, their visibility, their print faces), and the entry
//!   runs again.
//!
//! Before anything changes the history marker goes back to just before the record's first step,
//! so that the run reads the design as the part was made in it, and the new steps take the old
//! ones' place; it returns once, after the last change. The parts stay where the user put them:
//! the placement the first part has now, against the one the run gave it, is applied to every part
//! the edit places, and a part already where it goes is not moved. Joints hold their parts still,
//! so they are deleted before the edit (a rigid group's too; in one call for a plugin that asks,
//! [`Edit::joints_at_once`]) and made again by it, each turned as far as the old one of its type
//! that joined the same parts was (else the old one of its name, else of its type that moved the
//! same part, else the first of its type), whatever order the run makes them in: of a closed loop,
//! the first joint the record turned, which the rest of the loop follows. A part whose features are
//! given points or axes in the design's coordinates (chamfers and holes picked by points, a Shaft
//! Spline's face, a sheet metal body's face, patterns', revolves' and coils' axes, primitives'
//! bases) is put back at its component's origin while one of them changes, where the run gives
//! them and SolidCraft 0.51.2 takes them as it takes a new run's; one whose such features stay as
//! they were stays where it is.
//! Names follow the new inputs, except those the user gave, and each part's print face is marked
//! again once it is where it ends.
//!
//! The data is read in pieces of 1 MiB (`storage.get-document`, [`Host::read_data`]): SolidCraft
//! fails a run whose command result is larger, which `storage.get` of a big design's records would
//! be. Each run writes only its own record (`storage.patch`), so records follow undo and redo with
//! their parts.

use crate::manifest::{self, Meta};
use crate::model::{path_of, placement_of, world_of, Place, V3};
use crate::schema::{self, pick, Entry, Params, Ty};
use crate::{Failure, Host};
use serde_json::{json, Map, Value};

/// The input that carries a record's key from the edit form to its run. It is not one of the
/// entry's inputs: every entry's schema allows other properties that are numbers in a string, and
/// SolidCraft keeps them from the form to Apply.
pub const OP: &str = "op";

/// The records' format. 2 has parts; 3 has inputs that mean what this version's entries make of
/// them; 4 came with OmiWheels' chambered tire, whose insert left out is no longer a printed one;
/// 5 with OmiGears' steel output shafts and Geneva pins, which a gearbox, a reducer or a Geneva
/// drive now has unless it asks for a printed one; 6 with OmiPower's automatic clamp lips, which a
/// motor clamp now has unless it gives an angle. A record without one is from OmiGears 0.50.2,
/// which drew every gear in the design itself, one of format 2 from OmiGears 0.50.3, whose printed
/// holes took fixed fits, an OmiWheels tire of format 3 or less with no insert had a printed one,
/// and an OmiGears gearbox, reducer or Geneva drive of format 4 or less printed its output shaft or
/// its pin, and an OmiPower motor clamp of format 5 or less with no lips had 20° ones:
/// [`Edit::older`] says what their inputs meant.
const FORMAT: u64 = 6;

/// How the plugins end the name of a body that is not printed (a steel part, a machined worm): the
/// shape to buy or make, which a print check over the design leaves out.
const REFERENCE: &str = " (reference)";

/// The first format whose records have parts, which an edit can change in place.
const PARTS: u64 = 2;

/// The most bytes one read of the data returns.
const PIECE: u32 = 1 << 20;

/// The largest main document SolidCraft keeps for a plugin.
const MOST_DATA: usize = 16 << 20;

/// The commands Edit sends besides those of the entries it runs. A plugin that declares Edit has
/// them in its manifest ([`Edit::manifest`]).
pub const COMMANDS: [&str; 20] = [
    "body.rename",
    "browser.visibility",
    "component.activate",
    "component.delete",
    "component.list",
    "component.rename",
    "document.inspect",
    "joint.delete",
    "joint.drive",
    "joint.list",
    "model.faces",
    "occurrence.move",
    "sketch.redefine",
    "sketch.replace",
    "storage.patch",
    "timeline.delete",
    "timeline.redefine",
    "timeline.rename",
    "timeline.roll_to",
    "timeline.roll_to_end",
];

/// The commands an entry may read the design with: an edit's plan asks the design itself, so that
/// it refuses exactly what the run will, and the run is answered the same without asking again.
/// Any other command is taken for one that changes the design.
pub const READS: [&str; 12] = [
    "body.print_faces",
    "inspect.classify_points",
    "inspect.measure",
    "joint.list",
    "model.edges",
    "model.faces",
    "model.mesh",
    "parameters.list",
    "plugin.preview",
    "sketch.inspect",
    "storage.get",
    "timeline.inspect",
];

/// The features given points or axes in the design's coordinates: chamfers and fillets pick
/// edges by points, a hole is placed at one, a pattern turns about an axis or runs along
/// directions, a Shaft Spline picks the shaft's or the bore's face by a point, and a body
/// recognised as sheet metal its sheet's face. A run gives them where its part is built, at its
/// component's origin, and SolidCraft 0.51.2 misplaces such picks in a component placed away from
/// the origin.
const BY_POINTS: [&str; 7] = ["shaft_spline.insert", "sheet.recognize", "solid.chamfer", "solid.fillet", "solid.hole", "solid.pattern.circular", "solid.pattern.rectangular"];

/// The commands besides `solid.*` that add one feature to the active component, which
/// `timeline.redefine` changes as it does a solid's: a Shaft Spline cut into a shaft or a bore,
/// and a body recognised as sheet metal (a laser part, `crate::laser`).
const MORE_FEATURES: [&str; 2] = ["shaft_spline.insert", "sheet.recognize"];

/// Whether `command` adds a feature (not a sketch) to the active component.
fn adds_feature(command: &str) -> bool {
    command.starts_with("solid.") || MORE_FEATURES.contains(&command)
}

/// The features that stand at a point or turn about an axis given in the design's coordinates, as
/// [`BY_POINTS`]' do but with no pick: a revolve's and a coil's axis, a primitive's base or centre.
/// SolidCraft 0.51.2 takes them in the design's coordinates in a component placed away from the
/// origin too (a revolve's axis then misses its sketch's plane), so their part is put back at its
/// origin while they change, as for [`BY_POINTS`].
const AT_POINTS: [&str; 6] = ["solid.box", "solid.coil", "solid.cone", "solid.cylinder", "solid.revolve", "solid.sphere"];

/// Whether a part with a feature made by `command` goes back to its component's origin while it
/// changes.
fn parks(command: &str) -> bool {
    BY_POINTS.contains(&command) || AT_POINTS.contains(&command)
}

/// What a record of an older format ([`FORMAT`]) meant, spelled out in this version's inputs:
/// given the entry, the record's format, its inputs and the entry's form, it changes the inputs,
/// and says what an edit that keeps them tells the user, if anything.
pub type Older = fn(&str, u64, &mut Map<String, Value>, &Entry) -> Option<String>;

/// A plugin's declaration of Edit: which of its entries are editable. The rest of it (its name and
/// its forms, how it runs an entry) the plugin has already; the words of the `edit` entry have
/// defaults ([`Edit::new`]: "Edit part").
pub struct Edit {
    pub meta: &'static Meta,
    /// The entries whose runs are recorded and can be edited.
    pub entries: &'static [&'static str],
    /// Every entry's form, as the plugin's manifest has them.
    pub forms: fn() -> Vec<Entry>,
    /// Runs one of the plugin's entries (not `edit`).
    pub run: fn(&mut dyn Host, &str, &Value) -> Result<Value, Failure>,
    /// What the plugin calls one of its parts, in messages: "part", "gear".
    pub noun: &'static str,
    /// The `edit` entry's title, in its menu and on its ribbon button.
    pub title: &'static str,
    /// The pick field's key and title.
    pub pick: &'static str,
    pub pick_title: &'static str,
    /// The pick field's tooltip.
    pub help: &'static str,
    /// The section of the plugin's README the pick links to.
    pub anchor: &'static str,
    /// What a record of an older format meant, spelled out (OmiGears 0.50.2's and 0.50.3's).
    pub older: Option<Older>,
    /// Whether an edit deletes the record's joints in one call ([`AT_ONCE`]) rather than one call
    /// each ([`Edit::joints_at_once`]).
    pub joints_at_once: bool,
}

/// The command that deletes several joints in one call (`{"joints": [ids]}`), which a plugin whose
/// parts many joints hold lists with Edit's ([`Edit::joints_at_once`]).
pub const AT_ONCE: &str = "selection.delete";

impl Edit {
    /// Edit for the plugin `meta`: its entries `entries` are editable, `forms` gives every entry's
    /// form and `run` runs one.
    pub const fn new(meta: &'static Meta, entries: &'static [&'static str], forms: fn() -> Vec<Entry>, run: fn(&mut dyn Host, &str, &Value) -> Result<Value, Failure>) -> Edit {
        Edit {
            meta,
            entries,
            forms,
            run,
            noun: "part",
            title: "Edit part",
            pick: "part",
            pick_title: "Part",
            help: "The part to change: pick its body or one of its faces, and the form that made it opens with the inputs it was made with",
            anchor: "editing-a-part",
            older: None,
            joints_at_once: false,
        }
    }

    /// Other words for the `edit` entry: what a part is called, the entry's title, the pick field's
    /// key, title and tooltip, and the README section it links to.
    pub const fn naming(mut self, noun: &'static str, title: &'static str, pick: &'static str, pick_title: &'static str, help: &'static str, anchor: &'static str) -> Edit {
        self.noun = noun;
        self.title = title;
        self.pick = pick;
        self.pick_title = pick_title;
        self.help = help;
        self.anchor = anchor;
        self
    }

    /// What a record of an older format meant: `older` spells out its inputs as this version reads
    /// them.
    pub const fn older(mut self, older: Older) -> Edit {
        self.older = Some(older);
        self
    }

    /// An edit deletes the record's joints in one call ([`AT_ONCE`]), not one call each: for a
    /// plugin whose parts many joints hold (OmiDrive's cases, rings and pins, each rigid on its
    /// holder), so that an edit of its largest sets stays within a run's 256 host calls. The
    /// manifest then lists [`AT_ONCE`] with Edit's commands ([`Edit::commands`]).
    pub const fn joints_at_once(mut self) -> Edit {
        self.joints_at_once = true;
        self
    }

    /// The `edit` entry: a pick of a body or a face. It reads the design only, and is listed in the
    /// ribbon group of the first editable entry.
    pub fn entry(&self) -> Entry {
        let forms = (self.forms)();
        let group = self.entries.iter().find_map(|e| forms.iter().find(|f| f.name == *e)).map_or("", |f| f.group);
        let link: &'static str = Box::leak(format!("https://github.com/omigamedev/{}#{}", self.meta.id, self.anchor).into_boxed_str());
        Entry {
            name: "edit",
            title: self.title,
            ribbon: self.title,
            group,
            icon: "icons/edit.svg",
            job: false,
            read: true,
            hook: false,
            fields: vec![pick(self.pick, self.pick_title, &["body", "face"]).help(self.help).link(link)],
        }
    }

    /// The plugin's own commands and Edit's, sorted, each once: the manifest's `runtime.commands`.
    pub fn commands<'c>(&self, own: &[&'c str]) -> Vec<&'c str> {
        let at_once = Some(AT_ONCE).filter(|_| self.joints_at_once);
        let mut all: Vec<&'c str> = own.iter().copied().chain(COMMANDS.iter().copied()).chain(at_once).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// The plugin's `plugin.json`: its entries as [`Edit::written`], and its commands and Edit's.
    pub fn manifest(&self, commands: &[&str], hooks: bool) -> String {
        manifest::manifest(self.meta, &self.written(), &self.commands(commands), hooks)
    }

    /// The plugin's entries as its manifest has them, then `edit`. An editable entry's conditions
    /// are written lenient ([`schema::lenient`]): SolidCraft drops a call's input whose condition
    /// fails as it reads the call, and a script that edits a part leaves the fields the condition
    /// names to the record, which SolidCraft does not see. The form shows the same. An entry with a
    /// dialog hook is written as declared: SolidCraft gives each field a script leaves out its
    /// default before it reads the conditions, so a script that edits it gives the fields that
    /// control its inputs.
    pub fn written(&self) -> Vec<Entry> {
        let mut entries = (self.forms)();
        for entry in entries.iter_mut().filter(|e| self.entries.contains(&e.name) && !e.hook) {
            *entry = schema::lenient(entry);
        }
        entries.push(self.entry());
        entries
    }

    /// Runs `entry`: `edit`, which opens the form of the part picked; an editable entry, which makes
    /// its parts and records them, or, given `op`, changes the parts of that record; any other entry
    /// as the plugin runs it.
    pub fn execute(&self, host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
        if entry == "edit" {
            return self.open(host, params);
        }
        if !self.entries.contains(&entry) {
            return (self.run)(host, entry, params);
        }
        let mut inputs = params.clone();
        let key = inputs.as_object_mut().and_then(|m| m.remove(OP)).and_then(|v| match v {
            Value::String(s) => Some(s),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        });
        let Some(key) = key else {
            // An input out of its range is refused before anything is asked of the design.
            Params::check(&self.declared(entry)?, &inputs)?;
            let store = Store::load(host)?;
            return if store.writable {
                self.create(host, &store.new_key(), entry, &inputs, None)
            } else {
                // A newer version's data: the parts are made, and the records left alone.
                (self.run)(host, entry, &inputs)
            };
        };
        let store = Store::load(host)?;
        let name = self.meta.name;
        if !store.writable {
            return Err(Failure::Input(OP, format!("this design's {name} data was saved by a newer {name}: update the plugin to edit its {}s", self.noun)));
        }
        let Some(record) = store.get(&key).filter(|r| r.entry == entry) else {
            return Err(Failure::Input(OP, format!("names no {entry} {} of this design (record {key}); leave it out to make a new {}", self.noun, self.noun)));
        };
        let before = store.records.get(&key).cloned();
        self.edit(host, &key, &record, &inputs, before.as_ref())
    }

    /// The dialog hook (`dialog@0.1`) of a plugin whose forms have one, around the plugin's own
    /// (`inner`). SolidCraft fills the inputs a script leaves out of such an entry with their
    /// defaults before the entry runs, so an edit could not tell them from inputs given: given
    /// `op`, each field the record holds defaults to its recorded value, over `inner`'s default.
    /// A form opened by Edit already holds those values, which a hook never overwrites.
    pub fn hook(&self, host: &mut dyn Host, entry: &str, values: &Value, inner: fn(&mut dyn Host, &str, &Value) -> Result<Value, Failure>) -> Result<Value, Failure> {
        let mut patches = inner(host, entry, values)?;
        let key = match values.get(OP) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => return Ok(patches),
        };
        if !self.entries.contains(&entry) || !patches.is_object() {
            return Ok(patches);
        }
        let Some(record) = Store::load(host)?.get(&key).filter(|r| r.entry == entry) else { return Ok(patches) };
        let declared = self.declared(entry)?;
        let (recorded, _) = self.merged(&record, &json!({}), &declared);
        if let Some(map) = patches.as_object_mut() {
            for field in declared.fields.iter().filter(|f| !matches!(f.ty, Ty::Pick { .. })) {
                let Some(value) = recorded.get(field.key).filter(|v| !v.is_null()) else { continue };
                let patch = map.entry(field.key.to_owned()).or_insert_with(|| json!({}));
                if patch.is_object() {
                    patch["default"] = value.clone();
                }
            }
        }
        Ok(patches)
    }

    /// The form of `entry`.
    fn declared(&self, entry: &str) -> Result<Entry, Failure> {
        (self.forms)().into_iter().find(|e| e.name == entry).ok_or_else(|| Failure::Input("entry", format!("{} has no entry `{entry}`", self.meta.name)))
    }

    /// The inputs an edit runs with: the recorded ones (spelled out, for a record of an older
    /// format) with `given` laid over them, less what the entry no longer declares; and what the
    /// edit says of an older record's inputs, while `given` keeps them.
    fn merged(&self, record: &Record, given: &Value, declared: &Entry) -> (Value, Option<String>) {
        let mut params = record.params.clone();
        let mut note = None;
        let mut spelled = Map::new();
        if record.format < FORMAT {
            if let (Some(older), Some(map)) = (self.older, params.as_object_mut()) {
                let before = map.clone();
                note = older(&record.entry, record.format, map, declared);
                spelled = map.iter().filter(|(k, v)| before.get(*k) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect();
            }
        }
        if let (Some(map), Some(new)) = (params.as_object_mut(), given.as_object()) {
            for (k, v) in new {
                map.insert(k.clone(), v.clone());
            }
            map.retain(|k, _| declared.field(k).is_some());
        }
        // Inputs given over those the older record's were spelled out as have the last word.
        let kept = spelled.iter().all(|(k, v)| params.get(k) == Some(v));
        (params, note.filter(|_| kept))
    }

    /// Makes what `entry` makes and records it under `key`; `before` is the record it replaces.
    fn create(&self, host: &mut dyn Host, key: &str, entry: &str, inputs: &Value, before: Option<&Value>) -> Result<Value, Failure> {
        self.recorded(host, key, entry, inputs, before).map(|(out, _)| out)
    }

    /// [`Edit::create`], and the sketches and features the run made.
    fn recorded(&self, host: &mut dyn Host, key: &str, entry: &str, inputs: &Value, before: Option<&Value>) -> Result<(Value, Vec<u64>), Failure> {
        let declared = self.declared(entry)?;
        let picked = bind(host, &declared, inputs)?;
        let mut recorder = Recorder { host: &mut *host, steps: Vec::new(), home: None, made: Vec::new(), undo: Undo::default(), changed: false, read_faces: Vec::new() };
        let mut out = (self.run)(&mut recorder, entry, inputs)?;
        let Recorder { steps, home, undo, changed, .. } = recorder;
        if steps.is_empty() && !changed {
            // Nothing to edit: a record it replaces goes.
            if before.is_some() {
                host.run("storage.patch", json!({"patch": {"records": {key: null}}}))?;
            }
            return Ok((out, Vec::new()));
        }
        let ids = steps.iter().filter_map(Step::timeline_id).collect();
        let record = Record { entry: entry.to_owned(), params: inputs.clone(), steps, home: home.unwrap_or(0), format: FORMAT, picked, undo: changed.then_some(undo) };
        save(host, key, &record, before)?;
        out["record"] = json!(key);
        Ok((out, ids))
    }

    /// The `edit` entry: opens the form of the entry that made the picked body, filled with its
    /// inputs.
    fn open(&self, host: &mut dyn Host, params: &Value) -> Result<Value, Failure> {
        let (name, noun) = (self.meta.name, self.noun);
        let pick = params.get(self.pick).and_then(Value::as_array).and_then(|a| a.first()).ok_or_else(|| Failure::Input(self.pick, format!("pick a {noun} {name} made")))?;
        let picked = pick.get("name").or_else(|| pick.get("body")).and_then(Value::as_str).ok_or_else(|| Failure::Input(self.pick, format!("pick the {noun}'s body")))?.to_owned();
        let design = host.run("document.inspect", json!({"measure": false, "timeline": false, "bodies": true}))?;
        // A body seen through another placement of its component may carry more than its name: the
        // longest body name the pick holds is its body.
        let bodies = bodies_in(&design);
        let (body, feature) = bodies
            .iter()
            .find(|(n, _)| *n == picked)
            .or_else(|| bodies.iter().filter(|(n, _)| picked.contains(n.as_str())).max_by_key(|(n, _)| n.len()))
            .cloned()
            .ok_or_else(|| Failure::Input(self.pick, format!("there is no body called {picked}")))?;
        let store = Store::load(host)?;
        // A picked face that a run made (the wall of a hole cut into the body) names that run; then
        // the feature that made the body; then the component the body is in.
        let mut found = None;
        if let (Some("face"), Some(index)) = (pick.get("type").and_then(Value::as_str), pick.get("index").and_then(Value::as_u64)) {
            let faces = host.run("model.faces", json!({"body": body}))?;
            let face = faces.get("faces").and_then(Value::as_array).into_iter().flatten().find(|f| f.get("index").and_then(Value::as_u64) == Some(index));
            if let Some(made_by) = face.and_then(|f| f.get("name")).and_then(Value::as_str).and_then(face_feature) {
                found = store.holding(|r| r.holds_step(made_by));
            }
        }
        let found = match found.or_else(|| store.holding(|r| r.holds_step(feature))) {
            Some(found) => Some(found),
            None => {
                let components = host.run("component.list", json!({"compact": true, "bodies": true}))?;
                holder(&components, &body).and_then(|c| store.holding(|r| r.holds_component(c)))
            }
        };
        let (key, record) = found.ok_or_else(|| {
            // A plugin that keeps records for some of its entries only says which.
            let forms = (self.forms)();
            let kept: Vec<&str> = forms.iter().filter(|f| self.entries.contains(&f.name)).map(|f| f.title).collect();
            let why = if kept.len() == forms.len() {
                format!("{name} did not make it, or made it before it kept records")
            } else {
                let either = match kept.as_slice() {
                    [rest @ .., last] if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
                    _ => kept.join(""),
                };
                format!("{name} keeps them for what {either} makes, and did not make it so, or made it before it kept records")
            };
            Failure::Input(self.pick, format!("{body} has no {name} inputs to edit: {why}. To change what {name} cut into it, pick one of the faces it cut"))
        })?;
        let declared = self.declared(&record.entry)?;
        let (mut form, note) = self.merged(&record, &json!({}), &declared);
        if let Some(map) = form.as_object_mut() {
            // A pick is checked against the geometry as it is now, which the run changed: the form
            // opens without the recorded picks, and the edit keeps them unless new ones are picked.
            map.retain(|k, _| declared.field(k).is_some_and(|f| !matches!(f.ty, Ty::Pick { .. })));
            map.insert(OP.into(), json!(key));
        }
        host.open_form(&record.entry, &form)?;
        let mut out = Map::new();
        out.insert(noun.into(), json!(body));
        out.insert("entry".into(), json!(record.entry));
        out.insert("record".into(), json!(key));
        let mut out = Value::Object(out);
        if let Some(note) = note {
            warn(&mut out, note);
        }
        Ok(out)
    }

    /// Changes the parts of `record` to `given`, laid over its recorded inputs.
    fn edit(&self, host: &mut dyn Host, key: &str, record: &Record, given: &Value, before: Option<&Value>) -> Result<Value, Failure> {
        let declared = self.declared(&record.entry)?;
        let (inputs, note) = self.merged(record, given, &declared);
        // Every input is checked against the form before anything is asked of the design, and one
        // the record's inputs would leave unread is refused.
        self.unread(&declared, given, &inputs)?;
        Params::check(&declared, &inputs)?;
        let mut out = self.changed(host, key, record, &declared, inputs, before)?;
        if let Some(note) = note {
            warn(&mut out, note);
        }
        Ok(out)
    }

    /// Refuses an input the call `given` gives that `inputs`, the recorded ones with the call's
    /// laid over them, would leave unread because of fields the call left to the record: the part
    /// would stay as it was, and the reply say it changed. A form's call gives every field that
    /// shows, so only a script's is refused: it is told which fields to give with it.
    fn unread(&self, declared: &Entry, given: &Value, inputs: &Value) -> Result<(), Failure> {
        let noun = self.noun;
        for field in declared.fields.iter().filter(|f| !matches!(f.ty, Ty::Pick { .. })) {
            if given.get(field.key).is_none_or(Value::is_null) {
                continue;
            }
            let held = schema::held_back(declared, field.key, given, inputs);
            if held.is_empty() {
                continue;
            }
            let wants: Vec<&str> = held.iter().map(|h| h.wants.as_str()).collect();
            let is: Vec<String> = held.iter().map(|h| format!("its {} is {}", h.field, h.is)).collect();
            let give: Vec<&str> = held.iter().map(|h| h.field).collect();
            return Err(Failure::Input(field.key, format!("does not apply to this {noun} as it was made: it applies when {}, and {}. Give {} with it", wants.join(" and "), is.join(" and "), give.join(" and "))));
        }
        Ok(())
    }

    /// Changes the parts of `record` to `inputs`, checked.
    fn changed(&self, host: &mut dyn Host, key: &str, record: &Record, declared: &Entry, mut inputs: Value, before: Option<&Value>) -> Result<Value, Failure> {
        let design = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": true}))?;
        if record.undo.is_some() {
            return self.remake(host, key, record, &declared, inputs, &design, before);
        }
        rebind(&mut inputs, &declared, &record.picked, &bodies_in(&design));
        let mut components = host.run("component.list", json!({"compact": true}))?;
        let order = timeline_ids(&design);
        let alive = |s: &Step| s.timeline_id().is_some_and(|id| order.contains(&id));
        let there: Vec<u64> = components_in(&components).iter().map(|c| c.0).collect();

        // The record's steps: those made outside any part, then part by part. A record from before
        // parts has only the first.
        let (loose, old, joints) = grouped(&record.steps);
        if !old.iter().any(|p| there.contains(&p.component)) && !loose.iter().any(alive) {
            // The parts were deleted: the entry makes them anew under the same key.
            return self.create(host, key, &record.entry, &inputs, before);
        }
        let home = if there.contains(&record.home) { record.home } else { 0 };
        let active = components.get("active").and_then(Value::as_u64).unwrap_or(0);

        // The history marker goes back to just before the record's first step (when it is past
        // it): the run reads the design as the parts were made in it, and nothing rebuilds until
        // the marker returns, once, after the last change.
        let position = |id: u64| order.iter().position(|x| *x == id);
        let marker = marker_of(&design, &order);
        let first = record.steps.iter().filter_map(Step::timeline_id).filter_map(position).min().unwrap_or(order.len());
        let rolled = first < marker;
        if rolled {
            host.run("timeline.roll_to", json!({"position": first}))?;
        }

        // Every input and combination is checked, and the new steps planned, before anything else
        // changes. The plan sees the design as the run will: without the record's own names, its
        // new parts going where the old ones are.
        let own = own_names(&design, &components, record, &old);
        let mut seen = without(&components, &own);
        seen["active"] = json!(home);
        let (plan, reads) = {
            let mut planner =
                Planner { host: &mut *host, design: without(&design, &own), components: seen, loose: Plan::default(), parts: Vec::new(), made: Vec::new(), placements: Vec::new(), next: 0, reads: Vec::new(), temporary: Vec::new(), open: false };
            (self.run)(&mut planner, &record.entry, &inputs)?;
            planner.clean()?;
            (Plans { loose: planner.loose, parts: planner.parts }, planner.reads)
        };

        // The record's joints that were turned, each by what it joins and how far it was turned,
        // in the record's order. One that follows another through a coupling is turned by that one.
        let mut turned: Vec<Turned> = Vec::new();
        if !joints.is_empty() {
            let listed = host.run("joint.list", json!({"quiet": true}))?;
            let followers: Vec<u64> = listed.get("links").and_then(Value::as_array).into_iter().flatten().filter_map(|l| l.get("b").and_then(Value::as_u64)).collect();
            // Each recorded joint as the design has it now, by its id or the name SolidCraft gave it.
            let mut doomed: Vec<u64> = Vec::new();
            for (id, name) in &joints {
                let Some(joint) = listed_joint(&listed, *id, name.as_deref()) else { continue };
                let Some(found) = joint.get("id").and_then(Value::as_u64) else { continue };
                doomed.push(found);
                let Some(value) = joint.pointer("/values/0/value").and_then(Value::as_f64).filter(|v| v.abs() > 1e-9 && !followers.contains(&found)) else { continue };
                let end = |key: &str| joint.get(key).and_then(Value::as_u64).unwrap_or(0);
                let kind = joint.get("type").and_then(Value::as_str).unwrap_or_default().to_owned();
                let name = joint.get("name").and_then(Value::as_str).map(str::to_owned).or_else(|| name.clone());
                turned.push(Turned { joint: found, name, kind, a: end("a"), b: end("b"), value });
            }
            // The parts are read where they rest: a turned joint goes back to zero first, and the
            // joints in a closed loop with it go back with it.
            if !turned.is_empty() {
                let pending: Vec<(u64, Value)> = turned.iter().map(|t| (t.joint, json!(0))).collect();
                drive_one_by_one(host, pending, |v| v.abs() > 1e-9)?;
                components = host.run("component.list", json!({"compact": true}))?;
            }
            // Joints hold their parts still: they go, and the run makes them again.
            self.delete_joints(host, &doomed)?;
        }

        // Where the user put the parts: the first part's placement now, against the one its run
        // gave it.
        let user = old
            .iter()
            .find(|p| there.contains(&p.component))
            .and_then(|p| {
                let now = place_of(&placement(&components, p.occurrence)?);
                let given = p.at.as_deref().map_or(Place::HOME, place_of);
                Some(given.inverse().then(&now))
            })
            .unwrap_or(Place::HOME);

        // How each part of the new run is made, and what goes first.
        let occurrences = occurrences_in(&components);
        let mut doomed_steps: Vec<u64> = Vec::new();
        let loose_mode = if loose.is_empty() {
            Mode::Fresh
        } else if record.format >= PARTS && kinds(&loose) == plan.loose.kinds && loose.iter().all(alive) {
            Mode::InPlace
        } else {
            doomed_steps.extend(loose.iter().filter(|s| alive(s)).filter_map(Step::timeline_id));
            Mode::Rebuild
        };
        let mut modes = Vec::new();
        let mut doomed_components = Vec::new();
        let matched = matching(&plan.parts, &old, &components_in(&components));
        for (i, plan) in plan.parts.iter().enumerate() {
            let mode = match matched[i].map(|j| &old[j]).filter(|p| there.contains(&p.component)) {
                None => Mode::Fresh,
                Some(part) => {
                    if part.copies.len() != plan.copies || !part.copies.iter().all(|c| occurrences.contains(c)) {
                        // A placement cannot be taken away on its own: the part is made anew.
                        doomed_components.push(part.component);
                        Mode::Fresh
                    } else if kinds(&part.steps) == plan.kinds && part.steps.iter().all(alive) {
                        Mode::InPlace
                    } else {
                        doomed_steps.extend(part.steps.iter().filter(|s| alive(s)).filter_map(Step::timeline_id));
                        Mode::Rebuild
                    }
                }
            };
            modes.push(mode);
        }
        doomed_components.extend(old.iter().enumerate().filter(|(j, p)| !matched.contains(&Some(*j)) && there.contains(&p.component)).map(|(_, p)| p.component));
        let in_place = record.format >= PARTS
            && loose_mode != Mode::Rebuild
            && modes.iter().all(|m| *m == Mode::InPlace)
            && doomed_components.is_empty()
            && doomed_steps.is_empty()
            && !(loose.is_empty() && !plan.loose.kinds.is_empty());

        let going: Vec<u64> = doomed_steps.iter().copied().chain(old.iter().filter(|p| doomed_components.contains(&p.component)).flat_map(|p| p.steps.iter().filter_map(Step::timeline_id))).collect();
        let deleted_before = going.iter().filter(|id| position(**id).is_some_and(|i| i < marker)).count();
        if !doomed_steps.is_empty() {
            host.run("timeline.delete", json!({"features": doomed_steps}))?;
        }
        for component in &doomed_components {
            host.run("component.delete", json!({"component": component}))?;
        }
        // The component the user works in goes when it is one of those, and SolidCraft makes the
        // design active.
        let real = if doomed_components.contains(&active) { 0 } else { active };

        let bodies = bodies_in(&design);
        let mut editor = Editor {
            host: &mut *host,
            plugin: self.meta.name,
            noun: self.noun,
            old: old.clone(),
            loose: loose.clone(),
            modes,
            matched,
            loose_mode,
            user,
            home,
            home_at: placement_of(&components, home),
            wanted: (home, json!({"component": component_arg(home)})),
            real,
            remade: Vec::new(),
            swapped: Vec::new(),
            joint_ends: Vec::new(),
            own_names: own,
            timeline_names: names_in(&design),
            paths: old.iter().map(|p| path_of(&components, p.occurrence)).collect(),
            components: components.clone(),
            part: None,
            cursor: 0,
            loose_cursor: 0,
            copy_cursors: vec![0; old.len()],
            wanted_names: Vec::new(),
            feature_bodies: bodies,
            later: Vec::new(),
            steps: Vec::new(),
            placed: Vec::new(),
            made: Vec::new(),
            added: 0,
            occurrences: Vec::new(),
            marks: Vec::new(),
            reads,
            taken_timeline: lower(names_in(&design)),
            taken_components: lower(components_in(&components)),
            aliases: Vec::new(),
            temporaries: 0,
            drawn: Vec::new(),
            moved: Vec::new(),
            reshaped: Vec::new(),
            parked: Vec::new(),
            settled: false,
        };
        let mut out = (self.run)(&mut editor, &record.entry, &inputs)?;
        editor.place_the_rest()?;
        // The sketches the record's took their contents from go, all in one call.
        if !editor.drawn.is_empty() {
            let drawn = std::mem::take(&mut editor.drawn);
            editor.host.run("timeline.delete", json!({"features": drawn}))?;
        }
        // The component the user worked in is active again: for one the edit made anew, the one
        // made in its place; for one it deleted, none (the design).
        let back = if doomed_components.contains(&active) { editor.remade.iter().find(|(old, _)| *old == active).map_or(0, |(_, new)| *new) } else { active };
        if editor.real != back {
            editor.host.run("component.activate", json!({"component": component_arg(back)}))?;
        }
        let Editor { wanted_names, later, mut steps, added, marks, joint_ends, swapped, .. } = editor;

        // The new joints turn as far as the old ones were, in the record's order: each the old
        // one of its kind that joined the same parts, else the old one of its name (whatever
        // order the run makes them in). A joint in a closed loop with one driven before it has
        // moved with that one, and stays where the loop put it: on the new parts its old value
        // would close the loop otherwise (a steering's knuckles after its servo saver).
        let new_joints: Vec<(u64, Option<String>)> = steps.iter().filter_map(|s| if let Step::Joint { id, name } = s { Some((*id, name.clone())) } else { None }).collect();
        let pending = turned_again(&turned, &new_joints, &joint_ends, &swapped);
        drive_one_by_one(host, pending, |v| v.abs() <= 1e-9)?;

        // The marker goes back where it was, among the features there are now.
        if marker >= order.len() {
            if rolled || added > 0 {
                host.run("timeline.roll_to_end", json!({}))?;
            }
        } else if rolled || added > 0 || deleted_before > 0 {
            host.run("timeline.roll_to", json!({"position": marker - deleted_before + if rolled { added } else { 0 }}))?;
        }

        // What there is now: a step of the record that fails undoes the edit; others are reported.
        let after = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": true}))?;
        let mine: Vec<u64> = steps.iter().filter_map(Step::timeline_id).collect();
        failing(&after, &mine, &mut out)?;

        // Names follow the new inputs, now that every body is there to rename, except those the
        // user gave.
        let listed = host.run("component.list", json!({"compact": true}))?;
        let renamed = rename(host, wanted_names, &after, &listed, self.meta.name);
        for (command, args) in later {
            host.run(&command, args)?;
        }
        // Each part's print face, now that every part is where it ends: the point in the part's own
        // frame, through the placement it has now. A body the history marker leaves uncomputed keeps
        // the mark it had.
        let computed = bodies_in(&after);
        for (occurrence, body, local) in marks {
            if !computed.iter().any(|(b, _)| *b == body) {
                continue;
            }
            let now = renamed.bodies.iter().find(|(from, _)| *from == body).map_or_else(|| body.clone(), |(_, to)| to.clone());
            let point = occurrence.map_or(local, |o| world_of(&listed, o).point(local)).map(|v| (v * 1e6).round() / 1e6 + 0.0);
            if let Err(e) = host.run("body.print_face", json!({"body": now, "point": point})) {
                let why = match e {
                    Failure::Command(_, why) => why,
                    other => format!("{other:?}"),
                };
                warn(&mut out, format!("{now} has no print face: {why}"));
                if let Some(laid) = out.get_mut("print_faces").and_then(Value::as_array_mut) {
                    laid.retain(|b| b.as_str() != Some(body.as_str()));
                }
            }
        }
        // A body the edit makes a reference body (a part no longer printed, as a machined worm
        // became) loses the print face it had: an export or a print check would lay it on it.
        for (_, to) in renamed.bodies.iter().filter(|(from, to)| to.ends_with(REFERENCE) && !from.ends_with(REFERENCE)) {
            match host.run("body.print_face", json!({"body": to})) {
                Ok(_) | Err(Failure::Command(..)) => {}
                Err(other) => return Err(other),
            }
        }
        // The reply names the bodies as the run knew them and the components as the run named
        // them; now it names both as they are. The record keeps each name as the plugin gave it.
        rename_bodies(&mut out, &renamed.bodies);
        rename_components(&mut out, &renamed.components);
        let now = bodies_in(&after);
        for step in steps.iter_mut() {
            match step {
                Step::Feature { id, body, name, .. } => {
                    if let Some((made, _)) = now.iter().find(|(_, feature)| feature == id) {
                        if !renamed.kept_bodies.contains(id) {
                            *body = Some(renamed.bodies.iter().find(|(from, _)| from == made).map_or(made, |(_, to)| to).clone());
                        }
                    }
                    renamed.settle_name(*id, name);
                }
                Step::Sketch { id, name, .. } => renamed.settle_name(*id, name),
                Step::Part { component, name, .. } => renamed.settle_name(*component, name),
                _ => {}
            }
        }
        // The bodies the inputs pick now (new picks, or the old ones by the names they have now),
        // so that the next edit finds them again when the user renames them.
        let picked = bound(picked_names(declared, &inputs), &now, &record.picked);
        let new = Record { entry: record.entry.clone(), params: inputs, steps, home: record.home, format: FORMAT, picked, undo: None };
        save(host, key, &new, before)?;
        out["record"] = json!(key);
        out["edited"] = json!(if in_place { "in place" } else { "rebuilt" });
        Ok(out)
    }

    /// Remakes the parts of a record whose run changed bodies it did not make: what it made goes,
    /// the bodies it changed are put back, and the entry runs again in the same place in the
    /// history, recorded under the same key.
    #[allow(clippy::too_many_arguments)]
    fn remake(&self, host: &mut dyn Host, key: &str, record: &Record, declared: &Entry, mut inputs: Value, design: &Value, before: Option<&Value>) -> Result<Value, Failure> {
        let undo = record.undo.clone().unwrap_or_default();
        let components = host.run("component.list", json!({"compact": true}))?;
        let there: Vec<u64> = components_in(&components).iter().map(|c| c.0).collect();
        let order = timeline_ids(design);
        let marker = marker_of(design, &order);
        let bodies = bodies_in(design);
        let mut going: Vec<u64> = undo.features.clone();
        going.extend(record.steps.iter().filter_map(Step::timeline_id));
        going.extend(undo.copies.iter().filter_map(|copy| bodies.iter().find(|(b, _)| b == copy).map(|(_, f)| *f)));
        going.retain(|id| order.contains(id));
        going.sort_unstable();
        going.dedup();
        let comps: Vec<u64> = record.steps.iter().filter_map(|s| if let Step::Part { component, .. } = s { Some(*component) } else { None }).chain(undo.components.iter().copied()).filter(|c| there.contains(c)).collect();
        let joints: Vec<(u64, Option<String>)> = record.steps.iter().filter_map(|s| if let Step::Joint { id, name } = s { Some((*id, name.clone())) } else { None }).collect();
        // The feature after the marker that the marker goes back before, once the run is made again.
        let anchor = order.get(marker..).into_iter().flatten().find(|id| !going.contains(id)).copied();
        let first = going.iter().filter_map(|id| order.iter().position(|x| x == id)).min().unwrap_or(order.len());
        let rolled = first < marker;
        if rolled {
            host.run("timeline.roll_to", json!({"position": first}))?;
        }
        if !joints.is_empty() {
            let listed = host.run("joint.list", json!({"quiet": true}))?;
            let found: Vec<u64> = joints.iter().filter_map(|(id, name)| listed_joint(&listed, *id, name.as_deref()).and_then(|j| j.get("id")).and_then(Value::as_u64)).collect();
            self.delete_joints(host, &found)?;
        }
        // The body transfers go with the cuts, so the bodies are back in the design before the
        // components they went into go.
        if !going.is_empty() {
            host.run("timeline.delete", json!({"features": going}))?;
        }
        for component in comps.iter().rev() {
            host.run("component.delete", json!({"component": component}))?;
        }
        // The bodies the run changed, as they were: their names, then their visibility and print
        // faces.
        let now = host.run("document.inspect", json!({"measure": false, "timeline": false, "bodies": true}))?;
        let mut left = bodies_in(&now);
        for (from, to) in undo.renamed.iter().rev() {
            if left.iter().any(|(b, _)| b == to) && !left.iter().any(|(b, _)| b == from) {
                host.run("body.rename", json!({"body": to, "name": from}))?;
                for (b, _) in left.iter_mut().filter(|(b, _)| b == to) {
                    *b = from.clone();
                }
            }
        }
        let names: Vec<String> = left.iter().map(|(b, _)| b.clone()).collect();
        // A body the user renamed since is picked by the name it has.
        rebind(&mut inputs, declared, &record.picked, &left);
        let hidden: Vec<&String> = undo.hidden.iter().filter(|b| names.contains(b)).collect();
        if !hidden.is_empty() {
            host.run("browser.visibility", json!({"visible": true, "items": hidden}))?;
        }
        for (body, face) in undo.faces.iter().filter(|(b, _)| names.contains(b)) {
            let point = if face.is_empty() {
                None
            } else {
                let faces = host.run("model.faces", json!({"body": body}))?;
                faces.get("faces").and_then(Value::as_array).into_iter().flatten().find(|f| f.get("name").and_then(Value::as_str) == Some(face.as_str())).and_then(|f| f.get("point").or_else(|| f.get("centroid")).cloned())
            };
            let mut args = json!({"body": body});
            if let Some(point) = point {
                args["point"] = point;
            }
            host.run("body.print_face", args)?;
        }
        let (mut out, made) = self.recorded(host, key, &record.entry, &inputs, before)?;
        // The marker goes back before the feature it was before.
        if rolled {
            match anchor {
                Some(anchor) => {
                    let now = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": false}))?;
                    match timeline_ids(&now).iter().position(|id| *id == anchor) {
                        Some(at) => host.run("timeline.roll_to", json!({"position": at}))?,
                        None => host.run("timeline.roll_to_end", json!({}))?,
                    };
                }
                None => {
                    host.run("timeline.roll_to_end", json!({}))?;
                }
            }
        }
        let after = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": false}))?;
        failing(&after, &made, &mut out)?;
        out["record"] = json!(key);
        out["edited"] = json!("rebuilt");
        Ok(out)
    }
}

impl Edit {
    /// Deletes `joints`: in one call when the plugin asks for that ([`Edit::joints_at_once`]), else
    /// one call each.
    fn delete_joints(&self, host: &mut dyn Host, joints: &[u64]) -> Result<(), Failure> {
        match joints {
            [] => {}
            [_, _, ..] if self.joints_at_once => {
                host.run(AT_ONCE, json!({"joints": joints}))?;
            }
            _ => {
                for id in joints {
                    host.run("joint.delete", json!({"joint": id}))?;
                }
            }
        }
        Ok(())
    }
}

/// Adds `note` to a reply's `warnings`.
fn warn(out: &mut Value, note: String) {
    let mut all: Vec<Value> = out.get("warnings").and_then(Value::as_array).cloned().unwrap_or_default();
    if !all.iter().any(|w| w.as_str() == Some(note.as_str())) {
        all.push(json!(note));
    }
    out["warnings"] = json!(all);
}

/// Fails the edit when one of `mine` fails to compute in `after`, which SolidCraft then undoes; a
/// feature of someone else's that fails is listed in the reply's `failing`.
fn failing(after: &Value, mine: &[u64], out: &mut Value) -> Result<(), Failure> {
    let mut others = Vec::new();
    for feature in after.get("timeline").and_then(Value::as_array).into_iter().flatten() {
        let Some(error) = feature.get("error").filter(|e| !e.is_null()) else { continue };
        let name = feature.get("name").and_then(Value::as_str).unwrap_or_default();
        if feature.get("id").and_then(Value::as_u64).is_some_and(|id| mine.contains(&id)) {
            return Err(Failure::Command(name.to_owned(), format!("failed with the new inputs: {}", error.as_str().map_or_else(|| error.to_string(), str::to_owned))));
        }
        others.push(json!({"feature": name, "error": error}));
    }
    if !others.is_empty() {
        out["failing"] = json!(others);
    }
    Ok(())
}

/// Drives each of `joints` (its id and the value it goes to) in turn. SolidCraft moves the other
/// joints of a closed loop with the one driven, so after each drive the joints still to drive are
/// read again, and only those whose first value `still` holds for are driven: the others moved
/// with it. One read a joint driven, none when one joint is.
fn drive_one_by_one(host: &mut dyn Host, mut joints: Vec<(u64, Value)>, still: impl Fn(f64) -> bool) -> Result<(), Failure> {
    while !joints.is_empty() {
        let (id, value) = joints.remove(0);
        host.run("joint.drive", json!({"joint": id, "value": value}))?;
        if joints.is_empty() {
            break;
        }
        let listed = host.run("joint.list", json!({"quiet": true}))?;
        joints.retain(|(id, _)| listed_joint(&listed, *id, None).and_then(|j| j.pointer("/values/0/value")).and_then(Value::as_f64).is_none_or(&still));
    }
    Ok(())
}

/// A recorded joint the user turned, as `joint.list` gave it before the edit: its id, its name,
/// its type, the placements it joins (0: the design) and how far it was turned.
#[derive(Clone, Debug, PartialEq)]
struct Turned {
    joint: u64,
    name: Option<String>,
    kind: String,
    a: u64,
    b: u64,
    value: f64,
}

/// The new joints to turn and how far, in the order of `turned` (the record's): each turned joint
/// goes to the new joint of its type that joins the same placements, the edit's (`swapped`: an
/// old placement and the new one made in its place; any other is kept), from `ends` (each new
/// joint's id, type and placements); else to the new joint of its name; else to the new joint of
/// its type that moves the same part (its `b`: a record made by an older version may have joined
/// the part to the design where the run now joins it to another part, and a name may follow the
/// inputs); else to the first new joint of its type; else to none. Each new joint takes one at most.
fn turned_again(turned: &[Turned], new: &[(u64, Option<String>)], ends: &[(u64, String, u64, u64)], swapped: &[(u64, u64)]) -> Vec<(u64, Value)> {
    let now = |o: u64| swapped.iter().find(|(old, _)| *old == o).map_or(o, |(_, new)| *new);
    let mut taken: Vec<u64> = Vec::new();
    let mut out = Vec::new();
    // Each pass matches every turned joint it can before a looser one tries the rest.
    let mut found: Vec<Option<u64>> = vec![None; turned.len()];
    for pass in 0..4 {
        for (i, t) in turned.iter().enumerate() {
            if found[i].is_some() {
                continue;
            }
            let free = |id: &u64| !taken.contains(id);
            let id = match pass {
                0 => ends.iter().find(|(id, kind, a, b)| free(id) && *kind == t.kind && *a == now(t.a) && *b == now(t.b)).map(|(id, ..)| *id),
                1 => new.iter().find(|(id, name)| free(id) && name.is_some() && *name == t.name).map(|(id, _)| *id),
                2 => ends.iter().find(|(id, kind, _, b)| free(id) && *kind == t.kind && t.b != 0 && *b == now(t.b)).map(|(id, ..)| *id),
                _ => ends.iter().find(|(id, kind, ..)| free(id) && *kind == t.kind).map(|(id, ..)| *id),
            };
            if let Some(id) = id {
                taken.push(id);
                found[i] = Some(id);
            }
        }
    }
    for (t, id) in turned.iter().zip(found) {
        if let Some(id) = id {
            out.push((id, json!(t.value)));
        }
    }
    out
}

/// The joint of `joint.list`'s reply that a recorded one is: by its id, else by the name SolidCraft
/// gave it.
fn listed_joint<'a>(listed: &'a Value, id: u64, name: Option<&str>) -> Option<&'a Value> {
    let joints = listed.get("joints")?.as_array()?;
    joints.iter().find(|j| j.get("id").and_then(Value::as_u64) == Some(id)).or_else(|| name.and_then(|n| joints.iter().find(|j| j.get("name").and_then(Value::as_str) == Some(n))))
}

/// The feature a face's persistent name says made it: `F12:side`, `F3:blend(…)#2`.
fn face_feature(face: &str) -> Option<u64> {
    let digits: String = face.strip_prefix('F')?.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The component that holds the body `body`, from `component.list`'s bodies (none: the design).
fn holder(list: &Value, body: &str) -> Option<u64> {
    list.get("components")?.as_array()?.iter().find(|c| c.get("bodies").and_then(Value::as_array).is_some_and(|b| b.iter().any(|n| n.as_str() == Some(body)))).and_then(|c| c.get("id")?.as_u64()).filter(|id| *id != 0)
}

/// The bodies `inputs` picks, by name, with the features that made them: one `document.inspect`,
/// and only when the entry takes picks and some are given.
fn bind(host: &mut dyn Host, declared: &Entry, inputs: &Value) -> Result<Vec<(String, u64)>, Failure> {
    let names = picked_names(declared, inputs);
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let design = host.run("document.inspect", json!({"measure": false, "timeline": false, "bodies": true}))?;
    Ok(bound(names, &bodies_in(&design), &[]))
}

/// Each of the bodies `names`, with the feature that made it: from `bodies` (the design's, with
/// the features that made them), else as `before` had it (a body the history marker leaves
/// uncomputed).
fn bound(names: Vec<String>, bodies: &[(String, u64)], before: &[(String, u64)]) -> Vec<(String, u64)> {
    names.into_iter().filter_map(|n| bodies.iter().chain(before).find(|(b, _)| *b == n).map(|(_, f)| (n, *f))).collect()
}

/// The bodies the picks of `inputs` name.
fn picked_names(declared: &Entry, inputs: &Value) -> Vec<String> {
    let mut names = Vec::new();
    for field in declared.fields.iter().filter(|f| matches!(f.ty, Ty::Pick { .. })) {
        for pick in inputs.get(field.key).and_then(Value::as_array).into_iter().flatten() {
            if let Some(name) = pick.get("name").or_else(|| pick.get("body")).and_then(Value::as_str) {
                if !names.iter().any(|n| n == name) {
                    names.push(name.to_owned());
                }
            }
        }
    }
    names
}

/// Gives each pick of `inputs` the name its body has now (`bodies`, with the features that made
/// them): a body the user renamed since it was picked is found by the feature that made it.
fn rebind(inputs: &mut Value, declared: &Entry, picked: &[(String, u64)], bodies: &[(String, u64)]) {
    if picked.is_empty() {
        return;
    }
    let now = |was: &str| picked.iter().find(|(n, _)| n == was).and_then(|(_, f)| bodies.iter().find(|(_, g)| g == f)).map(|(b, _)| b.clone());
    for field in declared.fields.iter().filter(|f| matches!(f.ty, Ty::Pick { .. })) {
        for pick in inputs.get_mut(field.key).and_then(Value::as_array_mut).into_iter().flatten() {
            for key in ["name", "body"] {
                let Some(was) = pick.get(key).and_then(Value::as_str).map(str::to_owned) else { continue };
                if bodies.iter().any(|(b, _)| *b == was) {
                    continue;
                }
                if let Some(name) = now(&was) {
                    pick[key] = json!(name);
                }
            }
        }
    }
}

/// One thing a run made.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// A part: its component, that component's first placement, where the run put it (none: where
    /// it was made), and the component's name as the plugin gave it.
    Part { component: u64, occurrence: u64, at: Option<Vec<f64>>, name: Option<String> },
    /// Another placement of the part with component `of`.
    Copy { of: u64, occurrence: u64, at: Option<Vec<f64>> },
    /// A sketch, its name as the plugin gave it, and the fingerprint of what the run drew
    /// ([`sketch_sum`]; none in a record from before fingerprints).
    Sketch { id: u64, name: Option<String>, sum: Option<String> },
    /// A feature, the body it made, and its name, as the plugin gave them, and the fingerprint of
    /// its inputs as the run gave them ([`fingerprint`]).
    Feature { id: u64, command: String, body: Option<String>, name: Option<String>, sum: Option<String> },
    /// A joint, by the id and the name SolidCraft gave it.
    Joint { id: u64, name: Option<String> },
}

impl Step {
    /// The timeline id of a sketch or feature.
    fn timeline_id(&self) -> Option<u64> {
        match self {
            Step::Sketch { id, .. } | Step::Feature { id, .. } => Some(*id),
            _ => None,
        }
    }

    fn to_json(&self) -> Value {
        let with = |mut v: Value, key: &str, value: &Option<String>| {
            if let Some(value) = value {
                v[key] = json!(value);
            }
            v
        };
        let placed = |mut v: Value, at: &Option<Vec<f64>>| {
            if let Some(at) = at {
                v["at"] = json!(at);
            }
            v
        };
        match self {
            Step::Part { component, occurrence, at, name } => with(placed(json!({"part": component, "occurrence": occurrence}), at), "name", name),
            Step::Copy { of, occurrence, at } => placed(json!({"copy": occurrence, "of": of}), at),
            Step::Sketch { id, name, sum } => with(with(json!({"sketch": id}), "name", name), "sum", sum),
            Step::Feature { id, command, body, name, sum } => with(with(with(json!({"feature": id, "command": command}), "body", body), "name", name), "sum", sum),
            Step::Joint { id, name } => with(json!({"joint": id}), "name", name),
        }
    }

    fn from_json(v: &Value) -> Option<Step> {
        let at = || v.get("at").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>()).filter(|a| a.len() == 12);
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
        if let Some(component) = v.get("part").and_then(Value::as_u64) {
            return Some(Step::Part { component, occurrence: v.get("occurrence")?.as_u64()?, at: at(), name: text("name") });
        }
        if let Some(occurrence) = v.get("copy").and_then(Value::as_u64) {
            return Some(Step::Copy { of: v.get("of")?.as_u64()?, occurrence, at: at() });
        }
        if let Some(id) = v.get("sketch").and_then(Value::as_u64) {
            return Some(Step::Sketch { id, name: text("name"), sum: text("sum") });
        }
        if let Some(id) = v.get("joint").and_then(Value::as_u64) {
            return Some(Step::Joint { id, name: text("name") });
        }
        Some(Step::Feature { id: v.get("feature")?.as_u64()?, command: v.get("command")?.as_str()?.to_owned(), body: text("body"), name: text("name"), sum: text("sum") })
    }

    /// "sketch", or a feature's command: what a plan compares.
    fn kind(&self) -> String {
        match self {
            Step::Feature { command, .. } => command.clone(),
            _ => "sketch".to_owned(),
        }
    }
}

fn kinds(steps: &[Step]) -> Vec<String> {
    steps.iter().map(Step::kind).collect()
}

/// How to put back what a run changed of bodies it did not make, before it runs again.
#[derive(Clone, Debug, Default, PartialEq)]
struct Undo {
    /// Components it made of bodies (`component.from_bodies`), and the features that moved the
    /// bodies into them.
    components: Vec<u64>,
    features: Vec<u64>,
    /// Bodies it copied in (`component.copy_bodies`).
    copies: Vec<String>,
    /// Bodies it renamed, in order: (from, to).
    renamed: Vec<(String, String)>,
    /// Bodies it hid.
    hidden: Vec<String>,
    /// Bodies whose print face it marked, with the face each had before ("" for none).
    faces: Vec<(String, String)>,
}

impl Undo {
    fn to_json(&self) -> Value {
        json!({
            "components": self.components,
            "features": self.features,
            "copies": self.copies,
            "renamed": self.renamed.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
            "hidden": self.hidden,
            "faces": self.faces.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
        })
    }

    fn from_json(v: &Value) -> Undo {
        let ids = |key: &str| v.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64).collect();
        let names = |key: &str| v.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        let pairs = |key: &str| {
            v.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(|p| Some((p.get(0)?.as_str()?.to_owned(), p.get(1)?.as_str()?.to_owned()))).collect()
        };
        Undo { components: ids("components"), features: ids("features"), copies: names("copies"), renamed: pairs("renamed"), hidden: names("hidden"), faces: pairs("faces") }
    }
}

/// A run's record: the entry that made the parts, its inputs and its steps.
#[derive(Clone, Debug)]
struct Record {
    entry: String,
    params: Value,
    steps: Vec<Step>,
    /// The component the parts were made in (0: the design itself).
    home: u64,
    format: u64,
    /// The bodies its picks name, with the features that made them.
    picked: Vec<(String, u64)>,
    /// For a run that changed bodies it did not make: how to put them back.
    undo: Option<Undo>,
}

impl Record {
    fn to_json(&self) -> Value {
        let mut v = json!({"v": FORMAT, "entry": self.entry, "params": self.params, "steps": self.steps.iter().map(Step::to_json).collect::<Vec<_>>()});
        if self.home != 0 {
            v["home"] = json!(self.home);
        }
        if !self.picked.is_empty() {
            v["picked"] = json!(self.picked.iter().map(|(n, f)| json!([n, f])).collect::<Vec<_>>());
        }
        if let Some(undo) = &self.undo {
            v["undo"] = undo.to_json();
        }
        v
    }

    fn from_json(v: &Value) -> Option<Record> {
        let steps = v.get("steps")?.as_array()?.iter().map(Step::from_json).collect::<Option<Vec<_>>>()?;
        Some(Record {
            entry: v.get("entry")?.as_str()?.to_owned(),
            params: v.get("params")?.clone(),
            steps,
            home: v.get("home").and_then(Value::as_u64).unwrap_or(0),
            format: v.get("v").and_then(Value::as_u64).unwrap_or(1),
            picked: v.get("picked").and_then(Value::as_array).into_iter().flatten().filter_map(|p| Some((p.get(0)?.as_str()?.to_owned(), p.get(1)?.as_u64()?))).collect(),
            undo: v.get("undo").map(Undo::from_json),
        })
    }

    /// Whether the record made the sketch or feature `id`.
    fn holds_step(&self, id: u64) -> bool {
        self.steps.iter().any(|s| s.timeline_id() == Some(id)) || self.undo.as_ref().is_some_and(|u| u.features.contains(&id))
    }

    /// Whether the record made component `id`.
    fn holds_component(&self, id: u64) -> bool {
        self.steps.iter().any(|s| matches!(s, Step::Part { component, .. } if *component == id)) || self.undo.as_ref().is_some_and(|u| u.components.contains(&id))
    }
}

/// The plugin's records in the open design: `{"data_format": …, "records": {key: record}}`.
struct Store {
    records: Map<String, Value>,
    /// False when a newer version of the plugin saved the data: this one only reads it.
    writable: bool,
}

impl Store {
    /// Reads the plugin's data in pieces of 1 MiB, however large it has grown.
    fn load(host: &mut dyn Host) -> Result<Store, Failure> {
        let mut bytes: Vec<u8> = Vec::new();
        loop {
            let piece = host.read_data(bytes.len() as u64, PIECE)?;
            let full = piece.len() >= PIECE as usize;
            bytes.extend(piece);
            if !full || bytes.len() > MOST_DATA {
                break;
            }
        }
        let document: Value = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) };
        let format = document.get("data_format").and_then(Value::as_u64).unwrap_or(1);
        let records = document.get("records").and_then(Value::as_object).cloned().unwrap_or_default();
        Ok(Store { records, writable: format <= manifest::DATA_FORMAT })
    }

    fn get(&self, key: &str) -> Option<Record> {
        self.records.get(key).and_then(Record::from_json)
    }

    /// A key no record has: one more than the largest.
    fn new_key(&self) -> String {
        (self.records.keys().filter_map(|k| k.parse::<u64>().ok()).max().unwrap_or(0) + 1).to_string()
    }

    /// The first record that `holds`, with its key.
    fn holding(&self, holds: impl Fn(&Record) -> bool) -> Option<(String, Record)> {
        self.records.iter().filter_map(|(k, v)| Record::from_json(v).map(|r| (k.clone(), r))).find(|(_, r)| holds(r))
    }
}

/// Writes `record` under `key`. `storage.patch` merges objects, so a record that replaces one
/// (`before`) is written as the merge patch from that one to it: what it no longer has is deleted.
fn save(host: &mut dyn Host, key: &str, record: &Record, before: Option<&Value>) -> Result<(), Failure> {
    let new = record.to_json();
    let patch = match before {
        Some(old) => diff(old, &new),
        None => new,
    };
    host.run("storage.patch", json!({"patch": {"data_format": manifest::DATA_FORMAT, "records": {key: patch}}}))?;
    Ok(())
}

/// The RFC 7396 merge patch that turns `old` into `new`.
fn diff(old: &Value, new: &Value) -> Value {
    match (old, new) {
        (Value::Object(a), Value::Object(b)) => {
            let mut out = Map::new();
            for (k, v) in b {
                match a.get(k) {
                    Some(w) if w == v => {}
                    Some(w) => {
                        out.insert(k.clone(), diff(w, v));
                    }
                    None => {
                        out.insert(k.clone(), v.clone());
                    }
                }
            }
            for k in a.keys().filter(|k| !b.contains_key(*k)) {
                out.insert(k.clone(), Value::Null);
            }
            Value::Object(out)
        }
        _ => new.clone(),
    }
}

/// A recorded part: its component and placements, and its sketches and features in order.
#[derive(Clone, Debug, Default)]
struct OldPart {
    component: u64,
    occurrence: u64,
    at: Option<Vec<f64>>,
    name: Option<String>,
    steps: Vec<Step>,
    copies: Vec<u64>,
}

/// A record's steps: those made outside any part, the parts with theirs, and the joints.
fn grouped(steps: &[Step]) -> (Vec<Step>, Vec<OldPart>, Vec<(u64, Option<String>)>) {
    let (mut loose, mut old, mut joints) = (Vec::new(), Vec::<OldPart>::new(), Vec::new());
    for step in steps {
        match step {
            Step::Part { component, occurrence, at, name } => old.push(OldPart { component: *component, occurrence: *occurrence, at: at.clone(), name: name.clone(), ..OldPart::default() }),
            Step::Copy { of, occurrence, .. } => {
                if let Some(part) = old.iter_mut().find(|p| p.component == *of) {
                    part.copies.push(*occurrence);
                }
            }
            Step::Joint { id, name } => joints.push((*id, name.clone())),
            other => match old.last_mut() {
                Some(part) => part.steps.push(other.clone()),
                None => loose.push(other.clone()),
            },
        }
    }
    (loose, old, joints)
}

/// What a run would make of one part, or of what it makes outside the parts: learnt without a
/// design.
#[derive(Clone, Debug, Default, PartialEq)]
struct Plan {
    /// The part's name, as the run asks for its component.
    name: Option<String>,
    /// "sketch", or a feature's command.
    kinds: Vec<String>,
    copies: usize,
}

/// Which of the record's parts (`old`) each part the new run plans changes, by index (none: a part
/// made new). They go in order, the first changing the first: a part's role is where the run makes
/// it, and its name often follows its sizes (a gear's teeth). With fewer parts than before, a part
/// takes first the old one of its name (as the plugin gave it, or as it is called in `names`, the
/// design's components now), then the rest go in order: the part a run no longer makes is the one
/// that goes, not the last. With more parts than before they go in order too, unless the parts
/// that keep their names, in the order they come in both, are at least two more than in order:
/// then a part the run now makes between them (a differential's ring pins, once they differ from
/// its case pins) is made new, those keep their old selves, and each part between two of them
/// takes, in order, an old one between theirs.
fn matching(plans: &[Plan], old: &[OldPart], names: &[(u64, String)]) -> Vec<Option<usize>> {
    let mut matched = vec![None; plans.len()];
    let mut used = vec![false; old.len()];
    let same = |plan: &Plan, p: &OldPart| {
        plan.name.as_deref().is_some_and(|name| p.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)) || names.iter().any(|(id, n)| *id == p.component && n.eq_ignore_ascii_case(name)))
    };
    if plans.len() < old.len() {
        for (i, plan) in plans.iter().enumerate() {
            if let Some(j) = (0..old.len()).find(|j| !used[*j] && same(plan, &old[*j])) {
                matched[i] = Some(j);
                used[j] = true;
            }
        }
    } else if plans.len() > old.len() {
        let anchored = anchored(plans, old, &same);
        let alike = |m: &[Option<usize>]| m.iter().enumerate().filter(|(i, j)| j.is_some_and(|j| same(&plans[*i], &old[j]))).count();
        let ordered: Vec<Option<usize>> = (0..plans.len()).map(|i| Some(i).filter(|i| *i < old.len())).collect();
        if alike(&anchored) >= alike(&ordered) + 2 {
            return anchored;
        }
    }
    let mut next = 0;
    for slot in matched.iter_mut().filter(|m| m.is_none()) {
        while next < old.len() && used[next] {
            next += 1;
        }
        if next < old.len() {
            *slot = Some(next);
            used[next] = true;
            next += 1;
        }
    }
    matched
}

/// [`matching`] by the names: the longest run of parts that keep their names, in the order they
/// come in both, each its old self; each part between two of them takes, in order, the first old
/// part left between theirs, and the rest are made new.
fn anchored(plans: &[Plan], old: &[OldPart], same: &dyn Fn(&Plan, &OldPart) -> bool) -> Vec<Option<usize>> {
    let (n, m) = (plans.len(), old.len());
    let mut longest = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            longest[i][j] = if same(&plans[i], &old[j]) { longest[i + 1][j + 1] + 1 } else { longest[i + 1][j].max(longest[i][j + 1]) };
        }
    }
    let mut matched = vec![None; n];
    let mut used = vec![false; m];
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if same(&plans[i], &old[j]) && longest[i][j] == longest[i + 1][j + 1] + 1 {
            matched[i] = Some(j);
            used[j] = true;
            (i, j) = (i + 1, j + 1);
        } else if longest[i + 1][j] >= longest[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    let mut floor = 0;
    for i in 0..n {
        if let Some(j) = matched[i] {
            floor = j + 1;
            continue;
        }
        let ceiling = matched[i + 1..].iter().flatten().next().copied().unwrap_or(m);
        if let Some(j) = (floor..ceiling).find(|j| !used[*j]) {
            matched[i] = Some(j);
            used[j] = true;
            floor = j + 1;
        }
    }
    matched
}

struct Plans {
    loose: Plan,
    parts: Vec<Plan>,
}

/// How a part of the new run is made.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    /// Each step changes the one the record has.
    InPlace,
    /// The record's component is kept; its steps were deleted and are made anew.
    Rebuild,
    /// A new component (or, outside the parts, new steps).
    Fresh,
}

/// The ids of the timeline in `document.inspect`'s reply, in order.
fn timeline_ids(design: &Value) -> Vec<u64> {
    design.get("timeline").and_then(Value::as_array).into_iter().flatten().filter_map(|f| f.get("id").and_then(Value::as_u64)).collect()
}

/// Timeline names by id.
fn names_in(design: &Value) -> Vec<(u64, String)> {
    design.get("timeline").and_then(Value::as_array).into_iter().flatten().filter_map(|f| Some((f.get("id")?.as_u64()?, f.get("name")?.as_str()?.to_owned()))).collect()
}

/// Bodies by name, with the feature that made each.
fn bodies_in(design: &Value) -> Vec<(String, u64)> {
    design.get("bodies").and_then(Value::as_array).into_iter().flatten().filter_map(|b| Some((b.get("name")?.as_str()?.to_owned(), b.get("feature")?.as_u64()?))).collect()
}

/// Components by id, with their names (the design itself, 0, left out).
fn components_in(list: &Value) -> Vec<(u64, String)> {
    list.get("components").and_then(Value::as_array).into_iter().flatten().filter_map(|c| Some((c.get("id")?.as_u64()?, c.get("name")?.as_str()?.to_owned()))).filter(|c| c.0 != 0).collect()
}

fn occurrences_in(list: &Value) -> Vec<u64> {
    list.get("components").and_then(Value::as_array).into_iter().flatten().flat_map(|c| c.get("occurrences").and_then(Value::as_array).into_iter().flatten()).filter_map(|o| o.get("id").and_then(Value::as_u64)).collect()
}

/// Every name of a kind there is now, in lower case: SolidCraft refuses a second feature, and a
/// second component, of a name (a feature and a component may share one).
fn lower(names: Vec<(u64, String)>) -> Vec<String> {
    names.into_iter().map(|(_, n)| n.to_lowercase()).collect()
}

/// The placement of `occurrence` in its parent, from `component.list`'s reply, as a row-major
/// 3 x 4 matrix. The reply's `transform` has the images of X, Y and Z and then the origin's as
/// its rows, and leaves out a placement that is where it was made. `None` when the placement is
/// gone.
fn placement(list: &Value, occurrence: u64) -> Option<Vec<f64>> {
    let found = list.get("components").and_then(Value::as_array)?.iter().flat_map(|c| c.get("occurrences").and_then(Value::as_array).into_iter().flatten()).find(|o| o.get("id").and_then(Value::as_u64) == Some(occurrence))?;
    let Some(rows) = found.get("transform").and_then(Value::as_array) else { return Some(Place::HOME.matrix()) };
    let at = |r: usize, c: usize| rows.get(r).and_then(|row| row.get(c)).and_then(Value::as_f64).unwrap_or(0.0);
    Some((0..3).flat_map(|i| [at(0, i), at(1, i), at(2, i), at(3, i)]).collect())
}

/// A row-major 3 x 4 matrix as a placement.
fn place_of(m: &[f64]) -> Place {
    let column = |c: usize| [m[c], m[4 + c], m[8 + c]];
    Place { x: column(0), y: column(1), z: column(2), at: column(3) }
}

/// How `component.activate` names component `id`: the design itself is `"root"`.
fn component_arg(id: u64) -> Value {
    if id == 0 {
        json!("root")
    } else {
        json!(id)
    }
}

/// Where `document.inspect` puts the history marker: the number of features before it.
fn marker_of(design: &Value, order: &[u64]) -> usize {
    design.get("marker").and_then(Value::as_u64).map_or(order.len(), |m| (m as usize).min(order.len()))
}

/// The record's own names, in lower case: its sketches, features, bodies and components, as they
/// are now. The run picks its names as if they were free.
fn own_names(design: &Value, components: &Value, record: &Record, old: &[OldPart]) -> Vec<String> {
    let ids: Vec<u64> = record.steps.iter().filter_map(Step::timeline_id).collect();
    let mut own: Vec<String> = names_in(design).into_iter().filter(|(id, _)| ids.contains(id)).map(|(_, n)| n.to_lowercase()).collect();
    own.extend(bodies_in(design).into_iter().filter(|(_, f)| ids.contains(f)).map(|(n, _)| n.to_lowercase()));
    own.extend(record.steps.iter().filter_map(|s| if let Step::Feature { body: Some(body), .. } = s { Some(body.to_lowercase()) } else { None }));
    own.extend(components_in(components).into_iter().filter(|(id, _)| old.iter().any(|p| p.component == *id)).map(|(_, n)| n.to_lowercase()));
    own
}

/// `document.inspect`'s or `component.list`'s reply without the things named in `own`.
fn without(reply: &Value, own: &[String]) -> Value {
    let mut reply = reply.clone();
    for key in ["timeline", "sketches", "bodies", "components"] {
        if let Some(items) = reply.get_mut(key).and_then(Value::as_array_mut) {
            items.retain(|item| item.as_str().or_else(|| item.get("name").and_then(Value::as_str)).is_none_or(|n| !own.contains(&n.to_lowercase())));
        }
    }
    reply
}

/// A name an edit wants for one of the record's things, with the name the plugin last gave it
/// (none: it is the plugin's to name, as a new thing is).
enum Wanted {
    Timeline { id: u64, to: String, given: Option<String> },
    Component { id: u64, to: String, given: Option<String> },
    /// The body the feature made.
    Body { feature: u64, to: String, given: Option<String> },
}

/// What the renaming at the end of an edit did.
#[derive(Default)]
struct Renamed {
    /// Bodies renamed: (from, to).
    bodies: Vec<(String, String)>,
    /// Components named otherwise than the run named them (the user's names, and those SolidCraft
    /// would not give): (the run's, the one now).
    components: Vec<(String, String)>,
    /// Each sketch, feature and component the plugin names, by id, with its name now.
    names: Vec<(u64, String)>,
    /// Those whose names the user gave: kept, and recorded as the plugin last gave them.
    kept: Vec<u64>,
    /// The features whose bodies' names the user gave.
    kept_bodies: Vec<u64>,
}

impl Renamed {
    /// The name the record keeps for the thing `id`: the one it has now, unless the user named it.
    fn settle_name(&self, id: u64, name: &mut Option<String>) {
        if self.kept.contains(&id) {
            return;
        }
        if let Some((_, now)) = self.names.iter().find(|(i, _)| *i == id) {
            *name = Some(now.clone());
        }
    }
}

/// Gives the record's sketches, features, components and bodies the names the edit wants, from the
/// names there are now. A name the user gave (one that is not the name the plugin last gave) is
/// kept. A name SolidCraft will not give stays as it is: the part is right either way.
fn rename(host: &mut dyn Host, wanted: Vec<Wanted>, design: &Value, components: &Value, plugin: &str) -> Renamed {
    let timeline = names_in(design);
    let parts = components_in(components);
    let bodies = bodies_in(design);
    let mut out = Renamed::default();
    let user_gave = |given: &Option<String>, now: &str| given.as_deref().is_some_and(|g| g != now);
    let (mut features, mut comps, mut solids, mut asked) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for w in wanted {
        match w {
            Wanted::Timeline { id, to, given } => {
                if let Some((_, now)) = timeline.iter().find(|(i, _)| *i == id) {
                    if user_gave(&given, now) {
                        out.kept.push(id);
                    } else {
                        features.push((id, now.clone(), to));
                    }
                }
            }
            Wanted::Component { id, to, given } => {
                if let Some((_, now)) = parts.iter().find(|(i, _)| *i == id) {
                    asked.push((id, to.clone()));
                    if user_gave(&given, now) {
                        out.kept.push(id);
                    } else {
                        comps.push((id, now.clone(), to));
                    }
                }
            }
            Wanted::Body { feature, to, given } => {
                if let Some((now, _)) = bodies.iter().find(|(_, f)| *f == feature) {
                    if user_gave(&given, now) {
                        out.kept_bodies.push(feature);
                    } else {
                        solids.push((feature, now.clone(), to));
                    }
                }
            }
        }
    }
    let done = settle(features, timeline.iter().map(|(_, n)| n.clone()).collect(), plugin, &mut |id, _, to| host.run("timeline.rename", json!({"feature": id, "name": to})).is_ok());
    let done_comps = settle(comps, parts.iter().map(|(_, n)| n.clone()).collect(), plugin, &mut |id, _, to| host.run("component.rename", json!({"component": id, "name": to})).is_ok());
    let done_bodies = settle(solids, bodies.iter().map(|(n, _)| n.clone()).collect(), plugin, &mut |_, now, to| host.run("body.rename", json!({"body": now, "name": to})).is_ok());
    for (id, now) in timeline.iter().chain(parts.iter()) {
        let after = done.iter().chain(&done_comps).find(|(i, _, _)| i == id).map_or(now, |(_, _, to)| to);
        out.names.push((*id, after.clone()));
    }
    for (id, run) in asked {
        let now = done_comps.iter().find(|(i, _, _)| *i == id).map(|(_, _, to)| to).or_else(|| parts.iter().find(|(i, _)| *i == id).map(|(_, n)| n));
        if let Some(now) = now.filter(|n| **n != run) {
            out.components.push((run, now.clone()));
        }
    }
    out.bodies = done_bodies.into_iter().map(|(_, from, to)| (from, to)).collect();
    out
}

/// Replaces the components' names in a reply's `components` list, the run's with those they have.
fn rename_components(value: &mut Value, renamed: &[(String, String)]) {
    for name in value.get_mut("components").and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some((_, now)) = name.as_str().and_then(|n| renamed.iter().find(|(run, _)| run == n)) {
            *name = json!(now);
        }
    }
}

/// Gives each of `items` (its key, its name now, the name wanted) its wanted name with `rename`.
/// `taken` holds every name of the kind. A name another item still has waits for that one; names
/// that wait on each other go through a temporary one; a name something else has is left. Returns
/// (key, name before, name after) for those renamed.
fn settle(items: Vec<(u64, String, String)>, mut taken: Vec<String>, plugin: &str, rename: &mut dyn FnMut(u64, &str, &str) -> bool) -> Vec<(u64, String, String)> {
    struct Item {
        key: u64,
        first: String,
        now: String,
        to: String,
    }
    let mut waiting: Vec<Item> = items.into_iter().filter(|(_, now, to)| now != to).map(|(key, now, to)| Item { key, first: now.clone(), now, to }).collect();
    let mut done = Vec::new();
    let mut aside = 0;
    let finish = |item: Item, done: &mut Vec<(u64, String, String)>| {
        if item.now != item.first {
            done.push((item.key, item.first, item.now));
        }
    };
    while !waiting.is_empty() {
        let has = |name: &str, taken: &[String]| taken.iter().any(|n| n.eq_ignore_ascii_case(name));
        if let Some(i) = waiting.iter().position(|it| !has(&it.to, &taken) || it.to.eq_ignore_ascii_case(&it.now)) {
            let mut item = waiting.remove(i);
            if rename(item.key, &item.now, &item.to) {
                taken.retain(|n| *n != item.now);
                taken.push(item.to.clone());
                item.now = item.to.clone();
            }
            finish(item, &mut done);
            continue;
        }
        // Every name wanted is taken. One that nothing waiting has can never come free.
        let stuck = waiting.iter().position(|it| !waiting.iter().any(|other| other.now.eq_ignore_ascii_case(&it.to)));
        if let Some(i) = stuck {
            let item = waiting.remove(i);
            finish(item, &mut done);
            continue;
        }
        // They wait on each other: one steps aside.
        aside += 1;
        let temporary = format!("{plugin} edit {aside}");
        let item = &mut waiting[0];
        if rename(item.key, &item.now, &temporary) {
            taken.retain(|n| *n != item.now);
            taken.push(temporary.clone());
            item.now = temporary;
        } else {
            let item = waiting.remove(0);
            finish(item, &mut done);
        }
    }
    done
}

/// Replaces the bodies' names in a reply: every `body` that is a name, and every name in a
/// `bodies` or `print_faces` list, that is one of the `renamed` old names.
fn rename_bodies(value: &mut Value, renamed: &[(String, String)]) {
    let swap = |v: &mut Value| {
        if let Some((_, to)) = v.as_str().and_then(|s| renamed.iter().find(|(from, _)| from == s)) {
            *v = json!(to);
        }
    };
    match value {
        Value::Array(items) => items.iter_mut().for_each(|v| rename_bodies(v, renamed)),
        Value::Object(map) => {
            for (key, v) in map.iter_mut() {
                match (key.as_str(), &mut *v) {
                    ("body", Value::String(_)) => swap(v),
                    ("bodies" | "print_faces", Value::Array(names)) => names.iter_mut().for_each(swap),
                    _ => rename_bodies(v, renamed),
                }
            }
        }
        _ => {}
    }
}

/// Whether `command` reads the design and changes nothing.
fn reads(command: &str) -> bool {
    READS.contains(&command)
}

/// Whether `command` makes a feature or a sketch in the component that is active (a sketch that
/// names no component of its own).
fn made_in_active(command: &str, args: &Value) -> bool {
    adds_feature(command) || command == "timeline.add" && args.pointer("/feature/component").is_none()
}

/// The timeline name a command asks for: a sketch's, or a feature's.
fn asked_name(command: &str, args: &Value) -> Option<String> {
    match command {
        "timeline.add" => args.pointer("/feature/name").and_then(Value::as_str).map(str::to_owned),
        c if adds_feature(c) => args.get("name").and_then(Value::as_str).map(str::to_owned),
        "component.create" => args.get("name").and_then(Value::as_str).map(str::to_owned),
        _ => None,
    }
}

/// Notes in `steps` what `command` made, from its inputs and its reply.
fn note(steps: &mut Vec<Step>, command: &str, args: &Value, reply: &Value) {
    let id = |key: &str| reply.get(key).and_then(Value::as_u64);
    match command {
        "component.create" => {
            if let (Some(component), Some(occurrence)) = (id("component"), id("occurrence")) {
                let name = reply.get("name").or_else(|| args.get("name")).and_then(Value::as_str).map(str::to_owned);
                steps.push(Step::Part { component, occurrence, at: None, name });
            }
        }
        "occurrence.copy" => {
            // A copy of a component, or of one of its placements shifted along the parent's axes
            // (`Run::again_by`), which goes where the run placed that one, shifted.
            let source = args.get("occurrence").and_then(Value::as_u64);
            let of = args.get("component").and_then(Value::as_u64).or_else(|| source.and_then(|o| component_placed(steps, o)));
            if let (Some(of), Some(occurrence)) = (of, id("occurrence")) {
                let at = source.map(|o| shifted(&run_placement(steps, o), translation(args))).filter(|m| !place_of(m).is_home());
                steps.push(Step::Copy { of, occurrence, at });
            }
        }
        "occurrence.move" => {
            let target = args.get("occurrence").and_then(Value::as_u64);
            let matrix: Option<Vec<f64>> = args.get("to_matrix").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect());
            for step in steps.iter_mut() {
                match step {
                    Step::Part { occurrence, at, .. } | Step::Copy { occurrence, at, .. } if Some(*occurrence) == target => *at = matrix.clone(),
                    _ => {}
                }
            }
        }
        "timeline.add" => {
            if let Some(feature) = id("feature") {
                steps.push(Step::Sketch { id: feature, name: asked_name(command, args), sum: Some(sketch_sum(args)) });
            }
        }
        "joint.as_built" => {
            if let Some(joint) = id("joint") {
                let name = reply.get("name").or_else(|| args.get("name")).and_then(Value::as_str).map(str::to_owned);
                steps.push(Step::Joint { id: joint, name });
            }
        }
        // A rigid group is a rigid joint from its first occurrence to each other one, which
        // SolidCraft names by the two occurrences' ids.
        "joint.rigid_group" => {
            let occurrences: Vec<Option<u64>> = args.get("occurrences").and_then(Value::as_array).into_iter().flatten().map(Value::as_u64).collect();
            let made = reply.get("joints").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64);
            for (k, joint) in made.enumerate() {
                let name = match (occurrences.first().copied().flatten(), occurrences.get(k + 1).copied().flatten()) {
                    (Some(first), Some(other)) => Some(format!("Rigid Group {first}:{other}")),
                    _ => None,
                };
                steps.push(Step::Joint { id: joint, name });
            }
        }
        c if adds_feature(c) => {
            if let Some(feature) = id("feature") {
                let body = reply.get("created_bodies").and_then(Value::as_array).and_then(|b| b.first()).and_then(Value::as_str).map(str::to_owned);
                steps.push(Step::Feature { id: feature, command: c.to_owned(), body, name: asked_name(command, args), sum: Some(fingerprint(args)) });
            }
        }
        _ => {}
    }
}

/// The component whose placement `occurrence` is, among the parts and copies `steps` noted.
fn component_placed(steps: &[Step], occurrence: u64) -> Option<u64> {
    steps.iter().find_map(|s| match s {
        Step::Part { component, occurrence: o, .. } if *o == occurrence => Some(*component),
        Step::Copy { of, occurrence: o, .. } if *o == occurrence => Some(*of),
        _ => None,
    })
}

/// Where the run put the placement `occurrence`, as `steps` noted it: where it was made when the
/// run did not move it.
fn run_placement(steps: &[Step], occurrence: u64) -> Vec<f64> {
    let at = steps.iter().find_map(|s| match s {
        Step::Part { occurrence: o, at, .. } | Step::Copy { occurrence: o, at, .. } if *o == occurrence => Some(at.clone()),
        _ => None,
    });
    at.flatten().unwrap_or_else(|| Place::HOME.matrix())
}

/// The shift a copy of a placement is asked for (`translate`), along the parent's axes.
fn translation(args: &Value) -> V3 {
    let t = args.get("translate").and_then(Value::as_array);
    [0, 1, 2].map(|i| t.and_then(|t| t.get(i)).and_then(Value::as_f64).unwrap_or(0.0))
}

/// The row-major 3 x 4 placement `m` shifted by `by` along its parent's axes.
fn shifted(m: &[f64], by: V3) -> Vec<f64> {
    let mut m = m.to_vec();
    for (i, v) in by.iter().enumerate() {
        m[4 * i + 3] += v;
    }
    m
}

/// A fingerprint of a feature's inputs as a run gave them, but for its names, which follow the
/// inputs at the end of an edit by renaming: FNV-1a over their JSON, whose keys serde_json writes
/// sorted. An edit leaves a step alone when the run asks for it what it asked before: no call for
/// a feature, three fewer for a sketch, which keeps an edit of many parts within a run's host
/// calls.
fn fingerprint(args: &Value) -> String {
    let mut args = args.clone();
    if let Some(map) = args.as_object_mut() {
        map.remove("name");
        map.remove("body_name");
    }
    format!("{:016x}", fnv(&args))
}

fn fnv(v: &Value) -> u64 {
    v.to_string().bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// A sketch's fingerprint: all it draws but its name, then its plane, then its curves' ids and how
/// they meet, without where they are (`<all>/<plane>/<curves>`). A sketch drawn anew on the plane
/// it was on keeps its place there (no `sketch.redefine`); one whose curves are the same ones,
/// meeting at the same points, leaves the features built on it their profiles.
fn sketch_sum(args: &Value) -> String {
    let mut drawn = args.clone();
    if let Some(feature) = drawn.get_mut("feature").and_then(Value::as_object_mut) {
        feature.remove("name");
    }
    let curves: Vec<Value> = args
        .pointer("/feature/sketch/curves")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|c| {
            let mut kept = Map::new();
            for key in ["id", "type", "a", "b", "c", "pts", "construction"] {
                if let Some(v) = c.get(key) {
                    kept.insert(key.into(), v.clone());
                }
            }
            Value::Object(kept)
        })
        .collect();
    format!("{:016x}/{:08x}/{:08x}", fnv(&drawn), fnv(args.pointer("/feature/plane").unwrap_or(&Value::Null)) as u32, fnv(&Value::Array(curves)) as u32)
}

/// What [`sketch_sum`] says of a sketch drawn as `now`, against the recorded `was`: whether
/// anything changed, whether its plane did, and whether its curves are other ones or meet
/// otherwise (a gear's teeth more or fewer), which leaves the features built on it profiles that
/// are not there, so an edit redefines them, their own inputs as they were: left as they were,
/// SolidCraft 0.51.2 fails them when the history rolls forward ("unknown complete source
/// profile"). A sketch redrawn with the same curves at other sizes leaves the features on it
/// alone. A record from before the curves were fingerprinted
/// says nothing of them: any change is taken for one.
fn sketch_changes(was: Option<&str>, now: &str) -> (bool, bool, bool) {
    let Some(was) = was else { return (true, true, true) };
    let mut old = was.split('/');
    let mut new = now.split('/');
    let (a, b) = (old.next().unwrap_or(""), new.next().unwrap_or(""));
    let (p, q) = (old.next().unwrap_or(""), new.next().unwrap_or(""));
    let (s, t) = (old.next().unwrap_or(""), new.next().unwrap_or(""));
    let changed = a != b;
    (changed, changed && (p.is_empty() || p != q), changed && (s.is_empty() || s != t))
}

/// Whether `args`, a feature's inputs, name one of the sketches `ids` (`sketch`, a loft's sections').
fn on_sketches(args: &Value, ids: &[u64]) -> bool {
    match args {
        Value::Object(map) => map.iter().any(|(k, v)| (k == "sketch" && v.as_u64().is_some_and(|id| ids.contains(&id))) || on_sketches(v, ids)),
        Value::Array(items) => items.iter().any(|v| on_sketches(v, ids)),
        _ => false,
    }
}

/// Passes every command on, noting the parts, sketches, features and joints it makes, and what it
/// does to bodies it did not make.
struct Recorder<'a> {
    host: &'a mut dyn Host,
    steps: Vec<Step>,
    /// The component the first part went into.
    home: Option<u64>,
    /// The bodies the run made, by their names now.
    made: Vec<String>,
    undo: Undo,
    /// Whether the run changed bodies it did not make.
    changed: bool,
    /// The print faces the run read: each body, and its face ("" for none).
    read_faces: Vec<(String, String)>,
}

impl Recorder<'_> {
    /// The name a body the run did not make had before the run renamed it.
    fn original(&self, name: &str) -> String {
        let mut name = name.to_owned();
        for (from, to) in self.undo.renamed.iter().rev() {
            if *to == name {
                name = from.clone();
            }
        }
        name
    }

    fn watch(&mut self, command: &str, args: &Value, reply: &Value) {
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
        self.made.extend(reply.get("created_bodies").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        match command {
            "component.from_bodies" => {
                for made in reply.get("components").and_then(Value::as_array).into_iter().flatten() {
                    self.undo.components.extend(made.get("component").and_then(Value::as_u64));
                    self.undo.features.extend(made.get("feature").and_then(Value::as_u64));
                }
                self.changed = true;
            }
            "component.copy_bodies" => {
                let copies: Vec<String> = reply.get("bodies").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
                self.made.extend(copies.iter().cloned());
                self.undo.copies.extend(copies);
                self.changed = true;
            }
            "body.rename" => {
                let (Some(from), Some(to)) = (text(args, "body"), text(args, "name")) else { return };
                match self.made.iter_mut().find(|m| **m == from) {
                    Some(made) => *made = to,
                    None => {
                        self.undo.renamed.push((from, to));
                        self.changed = true;
                    }
                }
            }
            "browser.visibility" if args.get("visible") == Some(&json!(false)) => {
                for item in args.get("items").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                    if !self.made.iter().any(|m| m == item) && !self.undo.hidden.iter().any(|h| h == item) {
                        self.undo.hidden.push(item.to_owned());
                        self.changed = true;
                    }
                }
            }
            "body.print_faces" => {
                for b in reply.get("bodies").and_then(Value::as_array).into_iter().flatten() {
                    let Some(body) = text(b, "body") else { continue };
                    let face = if b.get("status").and_then(Value::as_str) == Some("set") { text(b, "face").unwrap_or_default() } else { String::new() };
                    if !self.read_faces.iter().any(|(n, _)| *n == body) {
                        self.read_faces.push((body, face));
                    }
                }
            }
            "body.print_face" => {
                let Some(body) = text(args, "body") else { return };
                if self.made.contains(&body) {
                    return;
                }
                let original = self.original(&body);
                if let Some((_, face)) = self.read_faces.iter().find(|(n, _)| *n == original) {
                    if !self.undo.faces.iter().any(|(n, _)| *n == original) {
                        self.undo.faces.push((original, face.clone()));
                    }
                }
                self.changed = true;
            }
            _ => {}
        }
    }
}

impl Host for Recorder<'_> {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        let reply = self.host.run(command, args.clone())?;
        if command == "component.create" && self.home.is_none() {
            self.home = Some(args.get("parent").and_then(Value::as_u64).unwrap_or(0));
        }
        note(&mut self.steps, command, &args, &reply);
        self.watch(command, &args, &reply);
        Ok(reply)
    }
    fn progress(&mut self, fraction: f32, message: &str) {
        self.host.progress(fraction, message);
    }
    fn cancelled(&mut self) -> bool {
        self.host.cancelled()
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.host.open_form(entry, params)
    }
    fn log(&mut self, level: crate::Level, message: &str) {
        self.host.log(level, message);
    }
    fn read_data(&mut self, offset: u64, len: u32) -> Result<Vec<u8>, Failure> {
        self.host.read_data(offset, len)
    }
}

/// Answers like SolidCraft without changing the design, to learn the steps a run would make. What
/// a run reads (whether it is a preview, the printer profile, the bodies it is fitted to) is asked
/// of the design itself, so that the plan refuses exactly what the run will; the design's names
/// and components are as the edit found them.
struct Planner<'a> {
    host: &'a mut dyn Host,
    design: Value,
    components: Value,
    loose: Plan,
    parts: Vec<Plan>,
    /// The components the plan made.
    made: Vec<u64>,
    /// Their placements, each with its part's index.
    placements: Vec<(u64, usize)>,
    next: u64,
    /// The design's answers to the reads, which the edit's run takes again.
    reads: Vec<(String, Value, Value)>,
    /// The sketches the run made to read the design with ([`Planner::sketching`]) that it has not
    /// deleted yet.
    temporary: Vec<u64>,
    /// Whether such a sketch is open.
    open: bool,
}

impl Planner<'_> {
    fn plan(&mut self) -> &mut Plan {
        match self.parts.last_mut() {
            Some(part) => part,
            None => &mut self.loose,
        }
    }

    /// A sketch a run makes only to read the design with (`sketch.create`, a body projected into
    /// it with `sketch.project`, `sketch.finish`, read with `sketch.inspect` and deleted again:
    /// OmiLaser's silhouette of a body) is made in the design as the run makes it, so that the
    /// plan reads what the run will. The plan deletes one the run leaves ([`Planner::clean`]).
    fn sketching(&mut self, command: &str, args: &Value) -> Option<Result<Value, Failure>> {
        let reply = match command {
            "sketch.create" => {
                let reply = self.host.run(command, args.clone());
                if let Some(id) = reply.as_ref().ok().and_then(|r| r.get("sketch")).and_then(Value::as_u64) {
                    self.temporary.push(id);
                }
                self.open = reply.is_ok();
                reply
            }
            "sketch.project" if self.open => self.host.run(command, args.clone()),
            "sketch.finish" if self.open => {
                self.open = false;
                self.host.run(command, args.clone())
            }
            "timeline.delete" => {
                let id = args.get("feature").and_then(Value::as_u64)?;
                let at = self.temporary.iter().position(|t| *t == id)?;
                self.temporary.remove(at);
                self.host.run(command, args.clone())
            }
            _ => return None,
        };
        Some(reply)
    }

    /// Deletes the sketches the run made to read the design with and left: the plan leaves the
    /// design as it found it.
    fn clean(&mut self) -> Result<(), Failure> {
        if self.open {
            self.open = false;
            self.host.run("sketch.finish", json!({}))?;
        }
        if !self.temporary.is_empty() {
            let left = std::mem::take(&mut self.temporary);
            self.host.run("timeline.delete", json!({"features": left}))?;
        }
        Ok(())
    }
}

impl Host for Planner<'_> {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        match command {
            "document.inspect" => return Ok(self.design.clone()),
            "component.list" => return Ok(self.components.clone()),
            c if reads(c) => {
                let reply = self.host.run(command, args.clone())?;
                self.reads.push((command.to_owned(), args, reply.clone()));
                return Ok(reply);
            }
            _ => {}
        }
        if let Some(reply) = self.sketching(command, &args) {
            return reply;
        }
        // Ids that no design has, counting up as SolidCraft's do.
        self.next += 1;
        let id = (1 << 40) + self.next;
        Ok(match command {
            "component.create" => {
                self.parts.push(Plan { name: args.get("name").and_then(Value::as_str).map(str::to_owned), ..Plan::default() });
                self.made.push(id);
                self.placements.push((id + 1, self.parts.len() - 1));
                self.next += 1;
                json!({"component": id, "occurrence": id + 1, "name": args.get("name")})
            }
            "occurrence.copy" => {
                // Of a component, or of one of its placements.
                let by_component = args.get("component").and_then(Value::as_u64).and_then(|c| self.made.iter().position(|x| *x == c));
                let by_placement = || args.get("occurrence").and_then(Value::as_u64).and_then(|o| self.placements.iter().find(|(p, _)| *p == o).map(|(_, i)| *i));
                if let Some(i) = by_component.or_else(by_placement) {
                    self.parts[i].copies += 1;
                    self.placements.push((id, i));
                }
                json!({"occurrence": id})
            }
            "timeline.add" => {
                self.plan().kinds.push("sketch".into());
                json!({"feature": id})
            }
            "joint.as_built" => json!({"joint": id}),
            c if adds_feature(c) => {
                self.plan().kinds.push(c.to_owned());
                json!({"feature": id, "created_bodies": args.get("body_name").filter(|_| args["operation"] == json!("new")).into_iter().collect::<Vec<_>>()})
            }
            _ => json!({}),
        })
    }
    fn progress(&mut self, _: f32, _: &str) {}
    fn cancelled(&mut self) -> bool {
        self.host.cancelled()
    }
    fn open_form(&mut self, _: &str, _: &Value) -> Result<(), Failure> {
        Ok(())
    }
}

/// Turns a run's parts, sketches and features into changes of the record's (see the module's
/// text). The run sees the old ids and the bodies' names as they are, so its later joins and cuts
/// find them; names follow the new inputs at the end.
struct Editor<'a> {
    host: &'a mut dyn Host,
    plugin: &'static str,
    noun: &'static str,
    old: Vec<OldPart>,
    loose: Vec<Step>,
    modes: Vec<Mode>,
    /// The record's part each part of the run changes, by their indexes.
    matched: Vec<Option<usize>>,
    loose_mode: Mode,
    /// The placement the user gave the parts, on top of the run's own.
    user: Place,
    /// The component the parts are in: where the run puts new ones.
    home: u64,
    /// Where that component's first placement puts what it holds, in the design.
    home_at: Place,
    /// The component active as the run believes it, and how it asked for it.
    wanted: (u64, Value),
    /// The component SolidCraft has active.
    real: u64,
    /// The record's parts made anew in new components: (the old component, the new).
    remade: Vec<(u64, u64)>,
    /// Their placements: (the old, the new made in its place).
    swapped: Vec<(u64, u64)>,
    /// The joints the run made (`joint.as_built`): each one's id, type and the placements it
    /// joins.
    joint_ends: Vec<(u64, String, u64, u64)>,
    own_names: Vec<String>,
    /// The design's timeline names as the edit found them.
    timeline_names: Vec<(u64, String)>,
    /// Each old part's first placement, as its path from the design.
    paths: Vec<Vec<u64>>,
    components: Value,
    /// The part being built, by its index in the run.
    part: Option<usize>,
    /// The next of the old part's steps to change, and of those made outside the parts.
    cursor: usize,
    loose_cursor: usize,
    /// The next of each old part's other placements to reuse.
    copy_cursors: Vec<usize>,
    wanted_names: Vec<Wanted>,
    /// The bodies there were, with the features that made them.
    feature_bodies: Vec<(String, u64)>,
    /// Commands for the parts' sketches held until the marker is back past them.
    later: Vec<(String, Value)>,
    steps: Vec<Step>,
    /// Placements the run has placed.
    placed: Vec<u64>,
    /// Every placement of the run: its occurrence, whether it is new, and whether an earlier run
    /// placed it.
    made: Vec<(u64, bool, bool)>,
    /// Sketches and features added to the timeline.
    added: usize,
    /// Each part's first placement, by its index in the run.
    occurrences: Vec<u64>,
    /// The print faces the run asks for, marked once the edit is done: the part's placement (none:
    /// a body outside the parts, its point the design's), its body as the run knows it, and the
    /// point in the part's own frame.
    marks: Vec<(Option<u64>, String, V3)>,
    /// What the plan read of the design: the run is answered the same, without asking again.
    reads: Vec<(String, Value, Value)>,
    /// Every timeline name and every component name there is now, in lower case.
    taken_timeline: Vec<String>,
    taken_components: Vec<String>,
    /// The names the run gives its sketches and features, and the names they have while the edit
    /// lasts, where those differ: a later feature that names one (a pattern of it) is given the
    /// name it has.
    aliases: Vec<(String, String)>,
    temporaries: usize,
    /// The sketches drawn afresh for the record's own to take the contents of: deleted together,
    /// once the run is done.
    drawn: Vec<u64>,
    /// The parts put back at their origin while their features changed ([`Editor::park`]), and
    /// where each was.
    parked: Vec<(u64, Vec<f64>)>,
    /// Where the edit has moved placements to, in order: the rest are where `components` has them.
    moved: Vec<(u64, Vec<f64>)>,
    /// The record's sketches whose curves changed: the features on them are redefined.
    reshaped: Vec<u64>,
    /// Whether every part has gone to its place.
    settled: bool,
}

impl Editor<'_> {
    fn drift(&self, command: &str) -> Failure {
        Failure::Command(command.into(), format!("the edited {}'s steps no longer match its record", self.noun))
    }

    fn mode(&self) -> Mode {
        match self.part {
            Some(i) => self.modes.get(i).copied().unwrap_or(Mode::Fresh),
            None => self.loose_mode,
        }
    }

    /// The step of the record that the next sketch or feature of the run changes.
    fn next_old(&mut self) -> Option<Step> {
        match self.part {
            Some(i) => {
                let step = self.matched.get(i).copied().flatten().and_then(|j| self.old.get(j))?.steps.get(self.cursor).cloned();
                self.cursor += 1;
                step
            }
            None => {
                let step = self.loose.get(self.loose_cursor).cloned();
                self.loose_cursor += 1;
                step
            }
        }
    }

    /// A name for something made while its own name is taken, until the end.
    fn temporary(&mut self) -> String {
        loop {
            self.temporaries += 1;
            let name = format!("{} edit {}", self.plugin, self.temporaries);
            let lower = name.to_lowercase();
            if !self.taken_timeline.contains(&lower) && !self.taken_components.contains(&lower) {
                return name;
            }
        }
    }

    /// The names of the kind `command` gives.
    fn taken(&mut self, command: &str) -> &mut Vec<String> {
        if command == "component.create" {
            &mut self.taken_components
        } else {
            &mut self.taken_timeline
        }
    }

    /// Makes the component the run believes active the active one, before the run makes something
    /// in it.
    fn sync(&mut self) -> Result<(), Failure> {
        if self.real != self.wanted.0 {
            self.host.run("component.activate", self.wanted.1.clone())?;
            self.real = self.wanted.0;
        }
        Ok(())
    }

    /// `args` with the names of features it refers to (`features`, a pattern's) as they are now.
    fn unalias(&self, mut args: Value) -> Value {
        if let Some(names) = args.get_mut("features").and_then(Value::as_array_mut) {
            for name in names.iter_mut() {
                if let Some((_, now)) = name.as_str().and_then(|n| self.aliases.iter().find(|(a, _)| a == n)) {
                    *name = json!(now);
                }
            }
        }
        args
    }

    fn alias(&mut self, wanted: &str, now: &str) {
        if wanted != now {
            self.aliases.retain(|(a, _)| a != wanted);
            self.aliases.push((wanted.to_owned(), now.to_owned()));
        }
    }

    /// The path of the placement the sketches outside the parts are drawn in: the one the run made
    /// active, else the active component's first.
    fn loose_path(&self) -> Vec<u64> {
        let (component, args) = &self.wanted;
        if *component == 0 {
            return Vec::new();
        }
        if let Some(path) = args.get("path").and_then(Value::as_array) {
            return path.iter().filter_map(Value::as_u64).collect();
        }
        let first = self.components.get("components").and_then(Value::as_array).into_iter().flatten().find(|c| c.get("id").and_then(Value::as_u64) == Some(*component)).and_then(|c| c.pointer("/occurrences/0/id")).and_then(Value::as_u64);
        args.get("occurrence").and_then(Value::as_u64).or(first).map_or_else(Vec::new, |o| path_of(&self.components, o))
    }

    /// A part the run leaves where it is made is not moved by it. A kept one that an earlier run
    /// did place, and a new one when the user has moved the parts, go where the user's placement
    /// puts such a part; one put back at its origin while its features changed goes back where it
    /// was. Done once, when the run has placed its parts: before it joins them, or at its end.
    fn place_the_rest(&mut self) -> Result<(), Failure> {
        if std::mem::replace(&mut self.settled, true) {
            return Ok(());
        }
        for (occurrence, new, was_placed) in std::mem::take(&mut self.made) {
            if self.placed.contains(&occurrence) {
                continue;
            }
            if was_placed || new && !self.user.is_home() {
                self.move_to(occurrence, self.user.matrix())?;
            } else if let Some((_, m)) = self.parked.iter().find(|(o, _)| *o == occurrence).cloned() {
                self.move_to(occurrence, m)?;
            }
        }
        Ok(())
    }

    /// Puts the kept part being built back at its component's origin before a feature of it given
    /// points or axes in the design's coordinates ([`parks`]) changes, as a new run builds it; a
    /// part whose such features stay as they were stays where it is. It goes back where it was
    /// when the run places it, or once the run has placed its parts ([`Editor::place_the_rest`]);
    /// for a part the run has placed already, the placement to put it straight back to is
    /// returned.
    fn park(&mut self) -> Result<Option<(u64, Vec<f64>)>, Failure> {
        if !matches!(self.mode(), Mode::InPlace | Mode::Rebuild) {
            return Ok(None);
        }
        let Some(occurrence) = self.part.and_then(|i| self.occurrences.get(i).copied()) else { return Ok(None) };
        let Some(was) = self.now_at(occurrence).filter(|m| m.len() == 12 && !place_of(m).is_home()) else { return Ok(None) };
        self.move_to(occurrence, Place::HOME.matrix())?;
        if self.settled || self.placed.contains(&occurrence) {
            return Ok(Some((occurrence, was)));
        }
        if !self.parked.iter().any(|(o, _)| *o == occurrence) {
            self.parked.push((occurrence, was));
        }
        Ok(None)
    }

    /// Where `occurrence` is now: as the edit found it, or where the edit has put it since.
    fn now_at(&self, occurrence: u64) -> Option<Vec<f64>> {
        match self.moved.iter().rev().find(|(o, _)| *o == occurrence) {
            Some((_, m)) => Some(m.clone()),
            None => placement(&self.components, occurrence),
        }
    }

    /// Moves `occurrence` to `matrix`, unless it is there already (to a micrometre, and a
    /// millionth of a turn): no call for a part an edit leaves where it was.
    fn move_to(&mut self, occurrence: u64, matrix: Vec<f64>) -> Result<Value, Failure> {
        if self.now_at(occurrence).is_some_and(|m| m.len() == 12 && m.iter().zip(&matrix).all(|(a, b)| (a - b).abs() < 1e-6)) {
            return Ok(Value::Null);
        }
        let reply = self.host.run("occurrence.move", json!({"occurrence": occurrence, "to_matrix": matrix}))?;
        self.moved.push((occurrence, matrix));
        Ok(reply)
    }

    /// Redefines the record's sketch `old` (recorded with the fingerprint `was`) with what the run
    /// draws now: left as it is when that is what it drew before, moved to its new plane only when
    /// that changed; one whose curves changed is noted, so that the features on it are redefined.
    fn sketch_in_place(&mut self, command: &str, args: Value, old: u64, given: Option<String>, was: Option<String>) -> Result<Value, Failure> {
        let name = args.pointer("/feature/name").and_then(Value::as_str).unwrap_or_default().to_owned();
        let sum = sketch_sum(&args);
        let (changed, moved, reshaped) = sketch_changes(was.as_deref(), &sum);
        if reshaped {
            self.reshaped.push(old);
        }
        if changed {
            if args.pointer("/feature/component").is_none() {
                self.sync()?;
            }
            let mut fresh = args.clone();
            fresh["feature"]["name"] = json!(self.temporary());
            let reply = self.host.run(command, fresh)?;
            let temp = reply.get("feature").and_then(Value::as_u64).ok_or_else(|| Failure::Command(command.into(), "its reply has no sketch id".into()))?;
            self.host.run("sketch.replace", json!({"sketch": old, "from": temp, "keep_ids": true}))?;
            self.drawn.push(temp);
        }
        if moved {
            self.redefine_plane(&args, old)?;
        }
        if let Some(now) = self.timeline_names.iter().find(|(i, _)| *i == old).map(|(_, n)| n.clone()) {
            self.alias(&name, &now);
        }
        self.wanted_names.push(Wanted::Timeline { id: old, to: name, given: given.clone() });
        self.steps.push(Step::Sketch { id: old, name: given, sum: Some(sum) });
        Ok(json!({"feature": old}))
    }

    /// Puts the record's sketch `old` on the plane the run draws it on now (`args`).
    fn redefine_plane(&mut self, args: &Value, old: u64) -> Result<(), Failure> {
        // `sketch.replace` keeps the old sketch's plane. `flip: false` puts it on the plane's own
        // side, as a new sketch is.
        let plane = match &args["feature"]["plane"] {
            p if p["type"] == json!("origin") => json!({"plane": p["name"], "offset": 0.0}),
            p if p["type"] == json!("offset") => json!({"plane": p["base"]["name"], "offset": p["distance"]}),
            p => json!({"plane": p["plane"], "offset": 0.0, "frame": "component"}),
        };
        // A part placed more than once (a planet) needs the placement the sketch is drawn in.
        let path = match self.part {
            Some(i) => self.matched.get(i).copied().flatten().and_then(|j| self.paths.get(j)).cloned().unwrap_or_default(),
            None => self.loose_path(),
        };
        let mut redefine = json!({"sketch": old, "flip": false});
        if !path.is_empty() {
            redefine["author_path"] = json!(path);
        }
        if let (Some(r), Value::Object(p)) = (redefine.as_object_mut(), plane) {
            r.extend(p);
        }
        self.host.run("sketch.redefine", redefine)?;
        Ok(())
    }

    /// Redefines the record's feature `old` with the run's new inputs, unless they are the ones it
    /// was made with.
    fn feature_in_place(&mut self, command: &str, args: Value, old: Step) -> Result<Value, Failure> {
        let Step::Feature { id: old, command: recorded, body, name: given, sum: was } = old else { return Err(self.drift(command)) };
        if recorded != command {
            return Err(self.drift(command));
        }
        let sum = fingerprint(&args);
        // A feature on a sketch whose curves changed is redefined, so that it finds its profile
        // again (see sketch_changes).
        let changed = was.as_deref() != Some(sum.as_str()) || on_sketches(&args, &self.reshaped);
        if changed && BY_POINTS.contains(&command) {
            self.sync()?;
        }
        // The body as SolidCraft knows it: listed by the design, or, with the marker before its
        // feature, as the record has it. A redefined feature's body keeps its name, and the run's
        // later joins and cuts name it so; it takes its new name at the end, if it is there to
        // rename.
        let made = self.feature_bodies.iter().find(|(_, f)| *f == old).map(|(n, _)| n.clone()).or_else(|| body.clone());
        let mut params = self.unalias(args.clone());
        if let (Some(now), Some(wanted)) = (&made, args.get("body_name").and_then(Value::as_str)) {
            params["body_name"] = json!(now);
            self.wanted_names.push(Wanted::Body { feature: old, to: wanted.to_owned(), given: body.clone() });
        }
        if changed {
            let back = if parks(command) { self.park()? } else { None };
            self.host.run("timeline.redefine", json!({"feature": old, "command": command, "params": params}))?;
            if let Some((occurrence, was)) = back {
                self.move_to(occurrence, was)?;
            }
        }
        if let Some(name) = args.get("name").and_then(Value::as_str) {
            if let Some(now) = self.timeline_names.iter().find(|(i, _)| *i == old).map(|(_, n)| n.clone()) {
                self.alias(name, &now);
            }
            self.wanted_names.push(Wanted::Timeline { id: old, to: name.to_owned(), given: given.clone() });
        }
        // The record keeps the body's name as the plugin gave it, to tell the user's from it.
        self.steps.push(Step::Feature { id: old, command: command.to_owned(), body: body.or_else(|| made.clone()), name: given, sum: Some(sum) });
        Ok(json!({"feature": old, "created_bodies": made.into_iter().collect::<Vec<_>>()}))
    }

    /// Makes something new: under a temporary name while its own is taken, in the component the
    /// run believes active.
    fn make(&mut self, command: &str, mut args: Value) -> Result<Value, Failure> {
        if made_in_active(command, &args) {
            self.sync()?;
        }
        // The fingerprint of what the run asked for, before a temporary name or an alias: what the
        // next edit's run asks for is compared with it.
        let sum = if command == "timeline.add" { sketch_sum(&args) } else { fingerprint(&args) };
        let asked = asked_name(command, &args);
        let mut temporary = None;
        let clash = asked.as_ref().is_some_and(|n| self.taken(command).contains(&n.to_lowercase()));
        if let Some(asked) = asked.as_ref().filter(|_| clash) {
            let name = self.temporary();
            match command {
                "timeline.add" => args["feature"]["name"] = json!(name),
                _ => args["name"] = json!(name),
            }
            self.alias(asked, &name);
            temporary = Some(name);
        }
        let args = self.unalias(args);
        // A kept part's new feature given points or axes in the design's coordinates is made with
        // the part at its component's origin, as a new run makes it.
        let back = if adds_feature(command) && parks(command) { self.park()? } else { None };
        let reply = self.host.run(command, args.clone())?;
        if let Some((occurrence, was)) = back {
            self.move_to(occurrence, was)?;
        }
        if command == "timeline.add" || adds_feature(command) && reply.get("feature").is_some() {
            self.added += 1;
        }
        let made = |key: &str| reply.get(key).and_then(Value::as_u64);
        if let (Some(asked), Some(temp)) = (&asked, &temporary) {
            let id = if command == "component.create" { made("component") } else { made("feature") };
            if let Some(id) = id {
                self.wanted_names.push(if command == "component.create" { Wanted::Component { id, to: asked.clone(), given: None } } else { Wanted::Timeline { id, to: asked.clone(), given: None } });
            }
            let temp = temp.to_lowercase();
            self.taken(command).push(temp);
        } else if let Some(asked) = &asked {
            let asked = asked.to_lowercase();
            self.taken(command).push(asked);
        }
        // A body whose name was taken got another: it takes the one asked for at the end.
        if let (Some(feature), Some(wanted)) = (made("feature"), args.get("body_name").and_then(Value::as_str)) {
            let got = reply.get("created_bodies").and_then(Value::as_array).and_then(|b| b.first()).and_then(Value::as_str);
            if got.is_some_and(|g| g != wanted) {
                self.wanted_names.push(Wanted::Body { feature, to: wanted.to_owned(), given: None });
            }
        }
        let noted = self.steps.len();
        note(&mut self.steps, command, &args, &reply);
        if self.steps.len() > noted {
            if let Some(Step::Sketch { sum: s, .. } | Step::Feature { sum: s, .. }) = self.steps.last_mut() {
                *s = Some(sum);
            }
        }
        // The record keeps the name asked for, which the thing takes at the end.
        if let (Some(asked), Some(_)) = (&asked, &temporary) {
            match self.steps.last_mut() {
                Some(Step::Part { name, .. } | Step::Sketch { name, .. } | Step::Feature { name, .. }) => *name = Some(asked.clone()),
                _ => {}
            }
        }
        Ok(reply)
    }
}

impl Host for Editor<'_> {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        match command {
            c if reads(c) => match self.reads.iter().find(|(read, a, _)| read.as_str() == c && *a == args) {
                Some((_, _, reply)) => Ok(reply.clone()),
                None => self.host.run(command, args),
            },
            "document.inspect" | "component.list" => {
                let reply = self.host.run(command, args)?;
                // What is taken now, the record's own names with the rest.
                if command == "document.inspect" {
                    self.taken_timeline = lower(names_in(&reply));
                } else {
                    self.taken_components = lower(components_in(&reply));
                }
                let mut reply = without(&reply, &self.own_names);
                if command == "component.list" {
                    // New parts go where the record's parts are, whatever is active now.
                    reply["active"] = json!(self.home);
                }
                Ok(reply)
            }
            "component.create" => {
                let index = self.part.map_or(0, |i| i + 1);
                self.part = Some(index);
                self.cursor = 0;
                if self.mode() == Mode::Fresh {
                    let reply = self.make(command, args)?;
                    let occurrence = reply.get("occurrence").and_then(Value::as_u64);
                    if let Some(component) = reply.get("component").and_then(Value::as_u64) {
                        // SolidCraft makes a new component the active one.
                        self.real = component;
                        self.wanted = (component, json!({"component": component}));
                        if let Some(old) = self.matched.get(index).copied().flatten().map(|j| &self.old[j]) {
                            self.remade.push((old.component, component));
                            self.swapped.extend(occurrence.map(|o| (old.occurrence, o)));
                        }
                    }
                    if let Some(occurrence) = occurrence {
                        self.made.push((occurrence, true, false));
                    }
                    self.occurrences.push(occurrence.unwrap_or(0));
                    return Ok(reply);
                }
                let part = self.matched.get(index).copied().flatten().map(|j| self.old[j].clone()).ok_or_else(|| self.drift(command))?;
                self.occurrences.push(part.occurrence);
                // Its new features are made in it.
                self.wanted = (part.component, json!({"component": part.component}));
                if let Some(name) = args.get("name").and_then(Value::as_str) {
                    self.wanted_names.push(Wanted::Component { id: part.component, to: name.to_owned(), given: part.name.clone() });
                }
                self.steps.push(Step::Part { component: part.component, occurrence: part.occurrence, at: None, name: part.name.clone() });
                self.made.push((part.occurrence, false, part.at.is_some()));
                Ok(json!({"component": part.component, "occurrence": part.occurrence, "name": args.get("name")}))
            }
            // The run's component, made active when something is made in it.
            "component.activate" => {
                let id = args.get("component").and_then(Value::as_u64).unwrap_or(0);
                self.wanted = (id, args);
                Ok(Value::Null)
            }
            "occurrence.copy" => {
                // The part's other placements are kept: an edit that needs another number of them
                // made the part anew. A copy of a component, or of one of its placements shifted
                // (`Run::again_by`): that one goes where the run placed its source, shifted, and
                // the user's placement puts it, now.
                let source = args.get("occurrence").and_then(Value::as_u64);
                let of = args.get("component").and_then(Value::as_u64).or_else(|| source.and_then(|o| component_placed(&self.steps, o)));
                let goes = source.map(|o| place_of(&shifted(&run_placement(&self.steps, o), translation(&args))).then(&self.user).matrix());
                let reuse = self.old.iter().position(|p| Some(p.component) == of).and_then(|i| {
                    let occurrence = self.old[i].copies.get(self.copy_cursors[i]).copied();
                    self.copy_cursors[i] += 1;
                    occurrence
                });
                let (occurrence, reply) = match reuse {
                    Some(occurrence) => {
                        note(&mut self.steps, command, &args, &json!({"occurrence": occurrence}));
                        if goes.is_none() {
                            self.made.push((occurrence, false, true));
                        }
                        (occurrence, json!({"occurrence": occurrence}))
                    }
                    None => {
                        let reply = self.host.run(command, args.clone())?;
                        note(&mut self.steps, command, &args, &reply);
                        let Some(occurrence) = reply.get("occurrence").and_then(Value::as_u64) else { return Ok(reply) };
                        // SolidCraft copies the source where it is now, shifted.
                        if let Some(from) = source.and_then(|o| self.now_at(o).or_else(|| self.made.iter().any(|(m, new, _)| *m == o && *new).then(|| Place::HOME.matrix()))) {
                            self.moved.push((occurrence, shifted(&from, translation(&args))));
                        }
                        if goes.is_none() {
                            self.made.push((occurrence, true, false));
                        }
                        // A copy of a part made anew takes the place of the old part's copy.
                        let old = of.and_then(|c| self.remade.iter().find(|(_, new)| *new == c)).and_then(|(old, _)| self.old.iter().find(|p| p.component == *old));
                        let k = self.steps.iter().filter(|s| matches!(s, Step::Copy { of: o, .. } if Some(*o) == of)).count();
                        if let Some(was) = old.and_then(|p| p.copies.get(k.saturating_sub(1))) {
                            self.swapped.push((*was, occurrence));
                        }
                        (occurrence, reply)
                    }
                };
                if let Some(m) = goes {
                    self.move_to(occurrence, m)?;
                    self.placed.push(occurrence);
                }
                Ok(reply)
            }
            "occurrence.move" => {
                // The run's placement, then the user's.
                let mut placed = args.clone();
                let mut target = None;
                if let Some(matrix) = args.get("to_matrix").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>()).filter(|m| m.len() == 12) {
                    let m = place_of(&matrix).then(&self.user).matrix();
                    placed["to_matrix"] = json!(m);
                    target = Some(m);
                }
                let occurrence = args.get("occurrence").and_then(Value::as_u64);
                if let Some(occurrence) = occurrence {
                    self.placed.push(occurrence);
                }
                // A part already where it goes stays: most of an edited set does.
                let reply = match (occurrence, target) {
                    (Some(o), Some(m)) => self.move_to(o, m)?,
                    _ => self.host.run(command, placed)?,
                };
                // The record keeps the run's own placement: the user's is found against it.
                note(&mut self.steps, command, &args, &reply);
                Ok(reply)
            }
            "timeline.add" if self.mode() == Mode::InPlace => {
                let Some(Step::Sketch { id: old, name: given, sum }) = self.next_old() else { return Err(self.drift(command)) };
                self.sketch_in_place(command, args, old, given, sum)
            }
            c if adds_feature(c) && self.mode() == Mode::InPlace => {
                let Some(old) = self.next_old() else { return Err(self.drift(c)) };
                self.feature_in_place(c, args, old)
            }
            // Hiding a sketch waits until the marker is back past it.
            "browser.visibility" => {
                self.later.push((command.to_owned(), args));
                Ok(Value::Null)
            }
            // A print face waits until the edit is done: the body may not be computed while the
            // marker is back before the parts, and the part may move. The run gives the point where
            // a part it has just made is, which is its own frame in the home component.
            "body.print_face" => {
                let point: Option<Vec<f64>> = args.get("point").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect());
                let (Some(body), Some([x, y, z])) = (args.get("body").and_then(Value::as_str), point.as_deref().and_then(|p| <&[f64; 3]>::try_from(p).ok())) else {
                    return Ok(Value::Null);
                };
                match self.part {
                    Some(index) => {
                        let occurrence = self.occurrences.get(index).copied().unwrap_or(0);
                        self.marks.push((Some(occurrence), body.to_owned(), self.home_at.inverse().point([*x, *y, *z])));
                    }
                    None => self.marks.push((None, body.to_owned(), [*x, *y, *z])),
                }
                Ok(json!({"body": body}))
            }
            "joint.as_built" | "joint.rigid_group" | "joint.gear" | "joint.rack_pinion" | "joint.motion_link" => {
                // A joint holds its parts where they are: every part goes to its place first.
                self.place_the_rest()?;
                // Its frame, a point and the axis it turns about or slides along, is given where
                // the run places the parts: it goes where the user's placement puts them.
                let mut args = args;
                if let Some(at) = args.get_mut("at").filter(|_| !self.user.is_home()) {
                    let v3 = |v: Option<&Value>| v.and_then(Value::as_array).filter(|a| a.len() == 3).map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(0.0)));
                    let tidy = |v: V3| v.map(|x| if x.abs() < 1e-12 { 0.0 } else { (x * 1e9).round() / 1e9 + 0.0 });
                    if let Some(p) = v3(at.get("point")) {
                        at["point"] = json!(tidy(self.user.point(p)));
                    }
                    for key in ["z", "x"] {
                        if let Some(d) = v3(at.get(key)) {
                            at[key] = json!(tidy(self.user.direction(d)));
                        }
                    }
                }
                let reply = self.host.run(command, args.clone())?;
                note(&mut self.steps, command, &args, &reply);
                if let (Some(joint), "joint.as_built") = (reply.get("joint").and_then(Value::as_u64), command) {
                    let end = |key: &str| args.get(key).and_then(Value::as_u64).unwrap_or(0);
                    self.joint_ends.push((joint, args.get("type").and_then(Value::as_str).unwrap_or_default().to_owned(), end("a"), end("b")));
                }
                Ok(reply)
            }
            _ => self.make(command, args),
        }
    }
    fn progress(&mut self, fraction: f32, message: &str) {
        self.host.progress(fraction, message);
    }
    fn cancelled(&mut self) -> bool {
        self.host.cancelled()
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.host.open_form(entry, params)
    }
    fn log(&mut self, level: crate::Level, message: &str) {
        self.host.log(level, message);
    }
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
