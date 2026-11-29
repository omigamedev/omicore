//! Writes a plugin's `plugin.json` from its entries' declarations ([`crate::schema`]).

use crate::schema::{Entry, Field};
use serde_json::{json, Map, Value};

/// The format of the data a plugin keeps in a design (`runtime.data_format`). SolidCraft stamps the
/// data with the format of the plugin that last wrote it, and refuses a write over data a newer
/// format wrote; [`crate::edit`] writes the same number into the data itself, so that it can tell
/// newer data without reading the whole document in one command.
pub const DATA_FORMAT: u64 = 1;

/// What a plugin's manifest says about the plugin itself.
pub struct Meta {
    /// The plugin's id: its commands are `<id>.<entry>`, and its component is `<id>.wasm`.
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub description: &'static str,
    pub min_host_version: &'static str,
    /// The GitHub repository (`owner/name`) whose releases SolidCraft offers as updates.
    pub updates: &'static str,
    /// The icon of a ribbon group's button, from the group's label.
    pub group_icon: fn(&str) -> &'static str,
}

/// A field as a form has it: its JSON Schema, and what places it (its heading, its condition).
fn property(field: &Field) -> Map<String, Value> {
    match field.schema() {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

/// The length of `map` as JSON.
fn size(map: &Map<String, Value>) -> usize {
    Value::Object(map.clone()).to_string().len()
}

/// What a field refers to a shared definition with: the reference to the definition `name`, and
/// beside it its own keys where they differ from the definition's. SolidCraft inlines the
/// definition and takes the keys beside `$ref` over its own, so this stands for the field exactly;
/// it cannot take a key away, so a definition with a key the field has not is no use to it.
fn reference(name: &str, def: &Map<String, Value>, property: &Map<String, Value>) -> Option<Map<String, Value>> {
    if !def.keys().all(|k| property.contains_key(k)) {
        return None;
    }
    let mut out = Map::new();
    out.insert("$ref".into(), json!(format!("#/$defs/{name}")));
    out.extend(property.iter().filter(|(k, v)| def.get(*k) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())));
    Some(out)
}

/// What a field is written as: the reference to the definition `name` when that is shorter, else
/// the field itself.
fn written(name: &str, def: Option<&Map<String, Value>>, property: &Map<String, Value>) -> Map<String, Value> {
    def.and_then(|d| reference(name, d, property)).filter(|r| size(r) < size(property)).unwrap_or_else(|| property.clone())
}

/// A shared definition: its name under `$defs`, the field keys that refer to it, and what it holds.
struct Def {
    name: String,
    keys: Vec<&'static str>,
    def: Map<String, Value>,
}

/// A description this long, or longer, is worth a definition that fields of different keys share
/// (a stepped shaft's segment lengths', 52 long), when sharing it makes the manifest shorter.
const SHARED_DESCRIPTION: usize = 40;

/// What makes fields of different keys alike enough to share a definition: the same choices, or
/// the same long description on the same type (a stepped shaft's segments, a gearbox's gears).
fn likeness(property: &Map<String, Value>) -> Option<String> {
    if let Some(choices) = property.get("oneOf") {
        return Some(format!("oneOf {choices}"));
    }
    let description = property.get("description")?.as_str()?;
    (description.len() >= SHARED_DESCRIPTION).then(|| format!("{} {description}", property.get("type").unwrap_or(&Value::Null)))
}

/// How long a key's fields are as written now: against its own definition `def`, when it has one
/// (the definition's own line counted too), else plainly.
fn written_size(all: &[Map<String, Value>], def: Option<&Def>) -> usize {
    match def {
        Some(d) => d.name.len() + 5 + size(&d.def) + all.iter().map(|u| size(&written(&d.name, Some(&d.def), u))).sum::<usize>(),
        None => all.iter().map(size).sum(),
    }
}

/// The definitions once fields of different keys share them: keys alike ([`likeness`]), each by
/// its own definition when it has one or else by its every use being the same field, are defined
/// once, under the first one's key, when that makes the manifest shorter than their own
/// definitions do (a coupling's two bores' shapes and a shaft's bore's, say).
fn shared_definitions(uses: &[(&'static str, Vec<Map<String, Value>>)], keyed: Vec<Def>) -> Vec<Def> {
    let mut groups: Vec<(String, Vec<&'static str>)> = Vec::new();
    for (key, all) in uses {
        let like = match keyed.iter().find(|d| d.keys.contains(key)) {
            Some(d) => likeness(&d.def),
            None if all.iter().all(|u| u == &all[0]) => likeness(&all[0]),
            None => None,
        };
        let Some(like) = like else { continue };
        match groups.iter_mut().find(|(l, _)| *l == like) {
            Some((_, members)) => members.push(key),
            None => groups.push((like, vec![key])),
        }
    }
    let mut defs = keyed;
    for (_, members) in groups.into_iter().filter(|(_, m)| m.len() > 1) {
        let fields = |key: &str| uses.iter().find(|(k, _)| *k == key).map_or(&[][..], |(_, all)| all.as_slice());
        let name = members[0].to_string();
        let maps: Vec<&Map<String, Value>> = members.iter().flat_map(|k| fields(k)).collect();
        let def = consensus(&maps);
        let now: usize = members.iter().map(|k| written_size(fields(k), defs.iter().find(|d| d.keys.contains(k)))).sum();
        let merged = Def { name, keys: members.clone(), def };
        let shared: usize = written_size(&maps.iter().map(|m| (*m).clone()).collect::<Vec<_>>(), Some(&merged));
        if !merged.def.is_empty() && shared < now {
            defs.retain(|d| !d.keys.iter().any(|k| members.contains(k)));
            defs.push(merged);
        }
    }
    defs
}

/// The keys every one of `group` has, each with the value most of them give it (the first such,
/// on a tie).
fn consensus(group: &[&Map<String, Value>]) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(first) = group.first() else { return out };
    for key in first.keys().filter(|k| group.iter().all(|m| m.contains_key(*k))) {
        let values: Vec<&Value> = group.iter().map(|m| &m[key]).collect();
        let count = |v: &Value| values.iter().filter(|w| **w == v).count();
        let mut common = values[0];
        for v in &values {
            if count(v) > count(common) {
                common = v;
            }
        }
        out.insert(key.clone(), common.clone());
    }
    out
}

/// The definition the fields of one key share, when one makes the manifest shorter: the keys
/// that every field of a group has, each with its most common value there. The groups tried are
/// all the fields of the key, and for each of them the fields with the same keys as it.
fn definition(key: &str, uses: &[Map<String, Value>]) -> Option<Map<String, Value>> {
    if uses.len() < 2 {
        return None;
    }
    let plain: usize = uses.iter().map(size).sum();
    let mut groups: Vec<Vec<&Map<String, Value>>> = vec![uses.iter().collect()];
    groups.extend(uses.iter().map(|u| uses.iter().filter(|o| o.keys().eq(u.keys())).collect()));
    let mut best: Option<(usize, Map<String, Value>)> = None;
    for group in &groups {
        let def = consensus(group);
        // The definition's own line, `"key": {...},`, and every field as it would be written.
        let cost = key.len() + 5 + size(&def) + uses.iter().map(|u| size(&written(key, Some(&def), u))).sum::<usize>();
        if !def.is_empty() && cost < plain && best.as_ref().is_none_or(|(least, _)| cost < *least) {
            best = Some((cost, def));
        }
    }
    best.map(|(_, def)| def)
}

/// Panics on a condition SolidCraft would refuse the whole manifest for
/// ([`crate::schema::impossible_conditions`]), naming each: the build and the plugin's tests
/// fail here, not when SolidCraft installs the plugin.
fn refuse_impossible<'a>(entries: impl Iterator<Item = &'a Entry>) {
    let impossible: Vec<String> = entries.flat_map(crate::schema::impossible_conditions).collect();
    assert!(impossible.is_empty(), "SolidCraft refuses a manifest with a condition no value meets (\"impossible condition value\"):\n{}", impossible.join("\n"));
}

/// The definitions the fields of `entries` share (see [`manifest`]): each key's own, then those
/// that fields of different keys share.
fn shared<'a>(entries: impl Iterator<Item = &'a Entry>) -> Vec<Def> {
    // Every field as its forms have it, by key, the keys in the order they first come.
    let mut uses: Vec<(&'static str, Vec<Map<String, Value>>)> = Vec::new();
    for field in entries.flat_map(|e| &e.fields) {
        match uses.iter_mut().find(|(k, _)| *k == field.key) {
            Some((_, all)) => all.push(property(field)),
            None => uses.push((field.key, vec![property(field)])),
        }
    }
    let keyed: Vec<Def> = uses.iter().filter_map(|(key, all)| definition(key, all).map(|def| Def { name: key.to_string(), keys: vec![*key], def })).collect();
    shared_definitions(&uses, keyed)
}

/// An entry's properties as written, one a line in declared order, and the keys its form needs.
fn properties(entry: &Entry, defs: &[Def]) -> (Vec<String>, Vec<&'static str>) {
    let mut props = Vec::new();
    let mut required = Vec::new();
    for field in &entry.fields {
        let v = match defs.iter().find(|d| d.keys.contains(&field.key)) {
            Some(d) => Value::Object(written(&d.name, Some(&d.def), &property(field))),
            None => Value::Object(property(field)),
        };
        if field.required() {
            required.push(field.key);
        }
        props.push(format!("{}: {v}", json!(field.key)));
    }
    (props, required)
}

/// The manifest's first lines: the plugin itself, its capabilities and its updates.
fn head(meta: &Meta, capabilities: &[&str], defs: &[Def]) -> String {
    let mut out = String::from("{\n");
    for (key, value) in [
        ("id", json!(meta.id)),
        ("name", json!(meta.name)),
        ("version", json!(meta.version)),
        ("description", json!(meta.description)),
        ("min_host_version", json!(meta.min_host_version)),
        ("capabilities", json!(capabilities)),
        ("updates", json!({"github": meta.updates})),
    ] {
        out.push_str(&format!("{}: {value},\n", json!(key)));
    }
    let defs: Vec<String> = defs.iter().map(|d| format!("{}: {}", json!(d.name), Value::Object(d.def.clone()))).collect();
    out.push_str(&format!("\"$defs\": {{\n{}\n}},\n", defs.join(",\n")));
    out
}

/// The manifest as text. `entries` in menu order; `commands` the host commands the plugin may
/// call. A field that two entries or more ask for is defined once under `$defs`, with what its
/// uses have in common (its heading and its condition too, when they share them), and each use
/// refers to it and writes beside the reference only what it has otherwise. Fields of different
/// keys with the same choices, or the same long description, share a definition the same way,
/// named after the first of them. Properties are written one a line, in declared order
/// (SolidCraft draws them in that order), and without indentation: SolidCraft reads at most
/// 64 KiB of manifest. The plugin asks for `dialog@0.1` when `hooks` says so or an entry has a
/// dialog hook (`Entry::hook`), which the entry then declares.
///
/// Panics on a condition SolidCraft would refuse the whole manifest for
/// ([`crate::schema::impossible_conditions`]), naming each: the build and the plugin's tests
/// fail here, not when SolidCraft installs the plugin.
pub fn manifest(meta: &Meta, entries: &[Entry], commands: &[&str], hooks: bool) -> String {
    refuse_impossible(entries.iter());
    let hooks = hooks || entries.iter().any(|e| e.hook);
    let defs = shared(entries.iter());
    let mut texts = Vec::new();
    for entry in entries {
        let (props, required) = properties(entry, &defs);
        let job = if entry.job { ", \"job\": true" } else { "" };
        let hook = if entry.hook { ", \"dialog_hook\": true" } else { "" };
        let effect = if entry.read { "read" } else { "edit" };
        let slots = json!([{"kind": "menu", "name": entry.title}, {"kind": "ribbon", "name": entry.ribbon}]);
        let mut text = format!("{{\"name\": {}, \"effect\": {}{job}{hook},\n\"slots\": {slots},\n", json!(entry.name), json!(effect));
        text.push_str(&format!("\"input_schema\": {{\"type\": \"object\", \"x-solidcraft-icon\": {}", json!(entry.icon)));
        // A form of more than one field keeps its declared order, which its headings follow, and
        // folds at them: an editing entry's, and a reading one's, such as a check's.
        if !entry.read || entry.fields.len() > 1 {
            text.push_str(", \"x-solidcraft-field-order\": \"declared\", \"x-solidcraft-sections\": \"collapsible\"");
        }
        if !entry.read {
            // The record of the part an edit changes travels as `op` (`crate::edit::OP`), a number
            // in a string.
            let op = json!({"type": "string", "pattern": "^[0-9]+$"});
            text.push_str(&format!(", \"additionalProperties\": {op}"));
        }
        text.push_str(&format!(",\n\"properties\": {{\n{}\n}}", props.join(",\n")));
        if !required.is_empty() {
            text.push_str(&format!(",\n\"required\": {}", json!(required)));
        }
        text.push_str("}}");
        texts.push(text);
    }
    let mut capabilities = vec!["commands@0.2", "storage@0.1", "forms@0.1"];
    if hooks {
        capabilities.push("dialog@0.1");
    }
    let mut out = head(meta, &capabilities, &defs);
    out.push_str(&format!("\"runtime\": {{\n\"module\": {},\n", json!(format!("{}.wasm", meta.id))));
    out.push_str(&format!("\"commands\": {},\n", json!(commands)));
    out.push_str(&format!("\"data_format\": {DATA_FORMAT},\n"));
    out.push_str("\"limits\": {\"fuel\": 10000000000, \"memory_mib\": 64, \"deadline_ms\": 30000},\n");
    // One ribbon button for each group, its menu listing the group's entries in their order.
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for entry in entries {
        match groups.iter_mut().find(|(label, _)| *label == entry.group) {
            Some((_, names)) => names.push(entry.name),
            None => groups.push((entry.group, vec![entry.name])),
        }
    }
    let groups: Vec<String> = groups.iter().map(|(label, names)| json!({"label": label, "icon": (meta.group_icon)(label), "entries": names}).to_string()).collect();
    out.push_str(&format!("\"ribbon_groups\": [{}],\n", groups.join(",\n")));
    out.push_str(&format!("\"entries\": [\n{}\n]\n}}\n}}\n", texts.join(",\n")));
    out
}

/// One File › Export slot of an exporter plugin: its form, an [`Entry`] whose `name` is the slot's
/// and whose `title` is the label File › Export shows ("Export <label> (.ext)…"), and the file
/// extensions it writes, lowercase without the dot. The entry's ribbon, group, icon and flags are
/// not used.
pub struct Slot {
    pub entry: Entry,
    pub extensions: &'static [&'static str],
}

/// An exporter plugin's manifest as text (capability `formats@0.2`, world `exporter-plugin`):
/// `slots` in the Export list's order, `commands` the read-only commands it reads the design with.
/// Fields are written as [`manifest`] writes them, a field two slots share defined once, and it
/// panics as [`manifest`] does on a condition SolidCraft would refuse.
pub fn exporter(meta: &Meta, slots: &[Slot], commands: &[&str]) -> String {
    refuse_impossible(slots.iter().map(|s| &s.entry));
    let defs = shared(slots.iter().map(|s| &s.entry));
    let mut texts = Vec::new();
    for slot in slots {
        let entry = &slot.entry;
        let (props, required) = properties(entry, &defs);
        let mut text = format!(
            "{{\"name\": {}, \"kind\": \"exporter\", \"extensions\": {}, \"label\": {},\n",
            json!(entry.name),
            json!(slot.extensions),
            json!(entry.title)
        );
        text.push_str("\"input_schema\": {\"type\": \"object\"");
        if entry.fields.len() > 1 {
            text.push_str(", \"x-solidcraft-field-order\": \"declared\", \"x-solidcraft-sections\": \"collapsible\"");
        }
        text.push_str(&format!(",\n\"properties\": {{\n{}\n}}", props.join(",\n")));
        if !required.is_empty() {
            text.push_str(&format!(",\n\"required\": {}", json!(required)));
        }
        text.push_str("}}");
        texts.push(text);
    }
    let mut out = head(meta, &["formats@0.2"], &defs);
    out.push_str(&format!("\"runtime\": {{\n\"module\": {},\n", json!(format!("{}.wasm", meta.id))));
    out.push_str(&format!("\"commands\": {},\n", json!(commands)));
    out.push_str("\"limits\": {\"fuel\": 10000000000, \"memory_mib\": 64, \"deadline_ms\": 30000},\n");
    out.push_str(&format!("\"entries\": [\n{}\n]\n}}\n}}\n", texts.join(",\n")));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{above, choice, flag, int, num, opt, Field, When, FAR};

    const META: Meta = Meta {
        id: "sample",
        name: "Sample",
        version: "1.2.3",
        description: "A sample plugin.",
        min_host_version: "0.51.0",
        updates: "owner/sample",
        group_icon: |label| if label == "Gears" { "icons/gears.svg" } else { "icons/drives.svg" },
    };

    fn sample() -> Entry {
        Entry {
            name: "sample",
            title: "Sample gear",
            ribbon: "Sample",
            group: "Gears",
            icon: "icons/spur.svg",
            job: false,
            read: false,
            hook: false,
            fields: vec![
                int("teeth", "Teeth", 20, 6, 150),
                num("module", "Module (mm)", 2.0, 0.1, 50.0),
                above("thickness", "Face width (mm)", 10.0, 0.0, FAR),
                num("bore", "Bore (mm, 0 = none)", 0.0, 0.0, FAR),
                choice("bore_shape", "Bore shape", "round", &[opt("round", "Round"), opt("hex", "Hexagon")]).when(When::NonZero("bore")),
                flag("joints", "Joints", true).section("Options"),
            ],
        }
    }

    #[test]
    fn the_manifest_is_json_with_shared_fields_defined_once() {
        let twin = Entry { name: "twin", title: "Twin gear", ribbon: "Twin", group: "Gear drives", job: true, fields: vec![int("teeth", "Teeth", 20, 6, 150), int("mate_teeth", "Mate", 0, 0, 150)], ..sample() };
        let text = manifest(&META, &[sample(), twin], &["solid.extrude", "timeline.add"], false);
        let m: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!((&m["id"], &m["version"], &m["runtime"]["module"]), (&json!("sample"), &json!("1.2.3"), &json!("sample.wasm")));
        assert_eq!(m["$defs"]["teeth"], json!({"type": "integer", "title": "Teeth", "default": 20, "minimum": 6, "maximum": 150}));
        assert_eq!(m["$defs"].as_object().unwrap().len(), 1, "only what two entries share");
        let entries = m["runtime"]["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 2);
        let (a, b) = (&entries[0], &entries[1]);
        assert_eq!((a["name"].clone(), a.get("job"), b["job"].clone()), (json!("sample"), None, json!(true)));
        assert_eq!(a["slots"], json!([{"kind": "menu", "name": "Sample gear"}, {"kind": "ribbon", "name": "Sample"}]));
        let props = &a["input_schema"]["properties"];
        assert_eq!(props["teeth"], json!({"$ref": "#/$defs/teeth"}));
        assert_eq!(props["thickness"], json!({"type": "number", "title": "Face width (mm)", "default": 10, "exclusiveMinimum": 0, "maximum": 10000}));
        assert_eq!(props["bore_shape"]["x-solidcraft-visible-when"], json!({"not": {"field": "bore", "eq": 0}}));
        assert_eq!(props["joints"]["x-solidcraft-section"], json!("Options"));
        // Declared order is the form's order: the text keeps it.
        let at = |key: &str| text.find(&format!("\n\"{key}\":")).unwrap_or_else(|| panic!("no {key}"));
        let order = ["teeth", "module", "thickness", "bore", "bore_shape", "joints"];
        assert!(order.windows(2).all(|w| at(w[0]) < at(w[1])));
        assert_eq!(m["runtime"]["ribbon_groups"], json!([{"label": "Gears", "icon": "icons/gears.svg", "entries": ["sample"]}, {"label": "Gear drives", "icon": "icons/drives.svg", "entries": ["twin"]}]));
        assert_eq!(m["runtime"]["commands"], json!(["solid.extrude", "timeline.add"]));
        assert_eq!(a["input_schema"]["additionalProperties"]["pattern"], json!("^[0-9]+$"));
    }

    /// A property with its `$ref` inlined as SolidCraft inlines it: the definition, and over it the
    /// keys written beside the reference.
    fn expand(m: &Value, property: &Value) -> Value {
        let Some(reference) = property.get("$ref").and_then(Value::as_str) else { return property.clone() };
        let mut out = m["$defs"][reference.strip_prefix("#/$defs/").unwrap()].as_object().cloned().unwrap_or_else(|| panic!("no {reference}"));
        out.extend(property.as_object().unwrap().iter().filter(|(k, _)| *k != "$ref").map(|(k, v)| (k.clone(), v.clone())));
        Value::Object(out)
    }

    #[test]
    fn a_shared_field_writes_beside_its_reference_only_what_it_has_otherwise() {
        let shape = |when| choice("bore_shape", "Bore shape", "round", &[opt("round", "Round").image("pictures/round.png"), opt("hex", "Hexagon").image("pictures/hex.png")]).help("The shaft's section").when(when);
        let bore = || num("bore", "Bore (mm, 0 = none)", 0.0, 0.0, FAR).help("The shaft's diameter").link("https://example.com/forms#bores");
        let mut a = sample();
        (a.fields[3], a.fields[4]) = (bore(), shape(When::NonZero("bore")));
        let b = Entry { name: "b", fields: vec![int("teeth", "Teeth", 30, 6, 150), bore(), shape(When::NonZero("bore")), flag("joints", "Joints", true).section("Options")], ..sample() };
        let c = Entry {
            name: "c",
            fields: vec![int("teeth", "Pinion's teeth", 20, 6, 150), bore().section("Pinion"), shape(When::NonZero("bore").and(When::On("joints"))), flag("joints", "Joints", true).section("Options")],
            ..sample()
        };
        let d = Entry { name: "d", fields: vec![int("teeth", "Teeth", 20, 6, 150), bore(), shape(When::NonZero("bore"))], ..sample() };
        let entries = [a, b, c, d];
        let text = manifest(&META, &entries, &[], false);
        let m: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        let props = |i: usize| m["runtime"]["entries"][i]["input_schema"]["properties"].clone();
        // Every field, its definition inlined, is the field as its entry declares it.
        for (i, entry) in entries.iter().enumerate() {
            for field in &entry.fields {
                assert_eq!(expand(&m, &props(i)[field.key]), Value::Object(property(field)), "{} {}", entry.name, field.key);
            }
        }
        // Another default or title is all a use writes beside the reference.
        assert_eq!(m["$defs"]["teeth"]["default"], json!(20));
        assert_eq!(props(1)["teeth"], json!({"$ref": "#/$defs/teeth", "default": 30}));
        assert_eq!(props(2)["teeth"], json!({"$ref": "#/$defs/teeth", "title": "Pinion's teeth"}));
        // A heading or a condition that the uses share is defined once with the field; one use's
        // own is written beside its reference.
        assert_eq!(m["$defs"]["bore_shape"]["x-solidcraft-visible-when"], json!({"not": {"field": "bore", "eq": 0}}));
        assert_eq!(m["$defs"]["bore_shape"]["oneOf"][1]["x-solidcraft-image"], json!("pictures/hex.png"));
        for i in [0, 1, 3] {
            assert_eq!(props(i)["bore_shape"], json!({"$ref": "#/$defs/bore_shape"}));
        }
        assert_eq!(props(2)["bore_shape"].as_object().unwrap().keys().collect::<Vec<_>>(), ["$ref", "x-solidcraft-visible-when"]);
        assert_eq!(m["$defs"]["bore"]["x-solidcraft-help"], json!("https://example.com/forms#bores"));
        assert_eq!(props(2)["bore"], json!({"$ref": "#/$defs/bore", "x-solidcraft-section": "Pinion"}));
        assert_eq!(m["$defs"]["joints"]["x-solidcraft-section"], json!("Options"));
        // A field only one entry asks for is written out where it is.
        assert!(m["$defs"].get("module").is_none() && props(0)["module"].get("$ref").is_none());
    }

    #[test]
    fn fields_of_different_keys_with_the_same_choices_share_a_definition() {
        const SHAPES: [crate::schema::Opt; 3] = [
            opt("round", "Round").tip("A round section, lying on a flat").image("pictures/round.png"),
            opt("hex", "Hexagon").tip("Six flats, sized across them").image("pictures/hex.png"),
            opt("square", "Square").tip("Four flats, sized across them").image("pictures/square.png"),
        ];
        let long = "This segment's diameter or width across flats, in mm. 0: a millimetre less than the segment before it";
        let segment = |key: &'static str, title: &'static str, default: &'static str, size: &'static str| {
            [choice(key, title, default, &SHAPES).help("This segment's section").when(When::NonZero("count")), num(size, "Size (mm)", 0.0, 0.0, 30.0).help(long)]
        };
        let mut fields = vec![int("count", "Segments", 2, 0, 3)];
        fields.extend(segment("shape_1", "Segment 1", "round", "size_1"));
        fields.extend(segment("shape_2", "Segment 2", "hex", "size_2"));
        fields.extend(segment("shape_3", "Segment 3", "hex", "size_3"));
        // A short description is no reason to share.
        fields.push(num("short_1", "A", 1.0, 0.0, 5.0).help("Short"));
        fields.push(num("short_2", "B", 1.0, 0.0, 5.0).help("Short"));
        let e = Entry { name: "stepped", fields, ..sample() };
        let text = manifest(&META, std::slice::from_ref(&e), &[], false);
        let m: Value = serde_json::from_str(&text).unwrap();
        let props = &m["runtime"]["entries"][0]["input_schema"]["properties"];
        // The choices are written once, under the first key; each other field refers to them.
        assert_eq!(text.matches("pictures/hex.png").count(), 1, "{text}");
        assert_eq!(m["$defs"]["shape_1"]["oneOf"].as_array().unwrap().len(), 3);
        for key in ["shape_1", "shape_2", "shape_3"] {
            assert_eq!(props[key]["$ref"], json!("#/$defs/shape_1"), "{key}");
        }
        assert_eq!(props["shape_2"]["title"], json!("Segment 2"));
        assert_eq!(props["size_2"]["$ref"], json!("#/$defs/size_1"));
        assert!(props["short_2"].get("$ref").is_none() && m["$defs"].get("short_1").is_none());
        // Inlined, every field is as declared.
        for field in &e.fields {
            assert_eq!(expand(&m, &props[field.key]), Value::Object(property(field)), "{}", field.key);
        }
    }

    #[test]
    fn keys_alike_that_each_have_a_definition_share_one() {
        // A coupling's two bores' shapes and an adaptor's bore's: three keys of the same choices,
        // each in two entries, so each would have a definition of its own.
        const SHAPES: [crate::schema::Opt; 3] = [
            opt("round", "Round").tip("A plain hole, held by a set screw or a press fit").image("pictures/round.png"),
            opt("d", "D").tip("A flat a set screw bears on").image("pictures/d.png"),
            opt("hex", "Hexagon").tip("Six flats, sized across them").image("pictures/hex.png"),
        ];
        let shape = |key: &'static str, title: &'static str| choice(key, title, "round", &SHAPES).help("The bore's shape, as the shaft that goes in it has it");
        let coupling = |name: &'static str| Entry { name, fields: vec![shape("bore_a_shape", "Bore A"), shape("bore_b_shape", "Bore B")], ..sample() };
        let adaptor = |name: &'static str| Entry { name, fields: vec![shape("bore_shape", "Bore")], ..sample() };
        let entries = [coupling("coupling"), coupling("ujoint"), adaptor("adaptor"), adaptor("bearing")];
        let text = manifest(&META, &entries, &[], false);
        let m: Value = serde_json::from_str(&text).unwrap();
        // The choices are written once, under the first key, each field referring to them with
        // its own title.
        assert_eq!(text.matches("pictures/hex.png").count(), 1, "{text}");
        assert_eq!(m["$defs"].as_object().unwrap().len(), 1, "{}", m["$defs"]);
        for (k, entry) in entries.iter().enumerate() {
            let props = &m["runtime"]["entries"][k]["input_schema"]["properties"];
            for field in &entry.fields {
                assert_eq!(props[field.key]["$ref"], json!("#/$defs/bore_a_shape"), "{}.{}", entry.name, field.key);
                assert_eq!(expand(&m, &props[field.key]), Value::Object(property(field)), "{}.{}", entry.name, field.key);
            }
        }
    }

    #[test]
    fn a_reading_entry_takes_a_pick_and_nothing_else() {
        let edit = Entry {
            name: "edit",
            title: "Edit gear",
            ribbon: "Edit gear",
            group: "Gears",
            icon: "icons/edit.svg",
            job: false,
            read: true,
            hook: false,
            fields: vec![crate::schema::pick("gear", "Gear", &["body", "face"]).help("The gear to change")],
        };
        let m: Value = serde_json::from_str(&manifest(&META, &[edit], &[], true)).unwrap();
        let e = &m["runtime"]["entries"][0];
        assert_eq!(e["effect"], json!("read"));
        assert_eq!(e["input_schema"]["required"], json!(["gear"]));
        assert_eq!(e["input_schema"]["properties"]["gear"]["x-solidcraft-selection"], json!({"version": 1, "accept": ["body", "face"]}));
        assert!(e["input_schema"].get("additionalProperties").is_none());
        assert!(e["input_schema"].get("x-solidcraft-field-order").is_none(), "one field has no order to keep");
        assert!(m["capabilities"].as_array().unwrap().contains(&json!("dialog@0.1")));
        // An optional pick is not required: with nothing picked the form leaves it out.
        let check = Entry { name: "check", fields: vec![crate::schema::picks("bodies", "Bodies", &["body"], 8).optional()], ..sample() };
        let m: Value = serde_json::from_str(&manifest(&META, &[check], &[], false)).unwrap();
        assert!(m["runtime"]["entries"][0]["input_schema"].get("required").is_none());
    }

    #[test]
    fn a_reading_entry_with_sections_keeps_their_order() {
        let check = Entry {
            name: "check",
            title: "Check",
            ribbon: "Check",
            group: "Gears",
            icon: "icons/check.svg",
            job: false,
            read: true,
            hook: false,
            fields: vec![crate::schema::pick("part", "Part", &["body"]).section("Part"), flag("overlay", "Show it", true).section("Show")],
        };
        let m: Value = serde_json::from_str(&manifest(&META, &[check], &[], false)).unwrap();
        let schema = &m["runtime"]["entries"][0]["input_schema"];
        assert_eq!((&schema["x-solidcraft-field-order"], &schema["x-solidcraft-sections"]), (&json!("declared"), &json!("collapsible")));
        assert!(schema.get("additionalProperties").is_none(), "a check takes no record");
    }

    #[test]
    #[should_panic(expected = "sample.bore_shape: it shows when `bore` is not 0, but `bore` is at least 1, so it is never 0")]
    fn a_condition_solidcraft_would_refuse_fails_the_build() {
        // A bore of at least 1 mm is never 0: SolidCraft refuses `{"not": {"field": "bore", "eq":
        // 0}}` as an impossible condition value, and with it the whole manifest.
        let mut e = sample();
        e.fields[3] = num("bore", "Bore (mm)", 5.0, 1.0, FAR);
        manifest(&META, &[e], &[], false);
    }

    #[test]
    #[should_panic(expected = "lbrn2.gap: its condition names `placement` as \"grid\", which is none of its options (rows, design)")]
    fn an_exporters_condition_solidcraft_would_refuse_fails_the_build_too() {
        let fields = vec![choice("placement", "Placement", "rows", &[opt("rows", "In rows"), opt("design", "As placed")]), num("gap", "Gap (mm)", 3.0, 0.0, 50.0).when(When::Is("placement", "grid"))];
        exporter(&META, &[Slot { entry: Entry { name: "lbrn2", fields, ..sample() }, extensions: &["lbrn2"] }], &[]);
    }

    #[test]
    fn an_exporter_declares_its_slots_and_asks_only_for_formats() {
        let form = |name, title, extra: Vec<Field>| {
            let mut fields = vec![choice("placement", "Placement", "rows", &[opt("rows", "In rows"), opt("design", "As placed")]), num("gap", "Gap (mm)", 3.0, 0.0, 50.0).when(When::Is("placement", "rows"))];
            fields.extend(extra);
            Entry { name, title, fields, ..sample() }
        };
        let slots = [
            Slot { entry: form("lbrn2", "LightBurn project", vec![flag("notes", "Notes", true)]), extensions: &["lbrn2"] },
            Slot { entry: form("svg", "Laser SVG", vec![]), extensions: &["svg"] },
        ];
        let text = exporter(&META, &slots, &["document.inspect", "sketch.inspect"]);
        let m: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(m["capabilities"], json!(["formats@0.2"]));
        assert_eq!(m["runtime"]["commands"], json!(["document.inspect", "sketch.inspect"]));
        assert!(m["runtime"].get("ribbon_groups").is_none() && m["runtime"].get("data_format").is_none());
        let entries = m["runtime"]["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 2);
        let lbrn = &entries[0];
        assert_eq!((&lbrn["name"], &lbrn["kind"], &lbrn["extensions"], &lbrn["label"]), (&json!("lbrn2"), &json!("exporter"), &json!(["lbrn2"]), &json!("LightBurn project")));
        // An exporter's entry has no effect, slots, icon or job: SolidCraft refuses what it does not know.
        for key in ["effect", "slots", "job", "dialog_hook"] {
            assert!(lbrn.get(key).is_none(), "{key}");
        }
        let schema = &lbrn["input_schema"];
        assert!(schema.get("x-solidcraft-icon").is_none() && schema.get("additionalProperties").is_none());
        assert_eq!(schema["x-solidcraft-field-order"], json!("declared"));
        // The fields both slots ask for are defined once.
        assert_eq!(schema["properties"]["placement"], json!({"$ref": "#/$defs/placement"}));
        assert_eq!(m["$defs"]["gap"]["x-solidcraft-visible-when"], json!({"field": "placement", "eq": "rows"}));
        assert_eq!(schema["properties"]["notes"]["type"], json!("boolean"));
        assert!(entries[1]["input_schema"]["properties"].get("notes").is_none());
    }

    #[test]
    fn an_entry_with_a_dialog_hook_declares_it_and_the_plugin_asks_for_dialogs() {
        let hooked = Entry { hook: true, ..sample() };
        let m: Value = serde_json::from_str(&manifest(&META, &[hooked, Entry { name: "plain", ..sample() }], &[], false)).unwrap();
        let entries = m["runtime"]["entries"].as_array().unwrap();
        assert_eq!(entries[0]["dialog_hook"], json!(true));
        assert!(entries[1].get("dialog_hook").is_none());
        assert!(m["capabilities"].as_array().unwrap().contains(&json!("dialog@0.1")));
        // Without a hook, no dialogs.
        let m: Value = serde_json::from_str(&manifest(&META, &[sample()], &[], false)).unwrap();
        assert!(!m["capabilities"].as_array().unwrap().contains(&json!("dialog@0.1")));
    }
}
