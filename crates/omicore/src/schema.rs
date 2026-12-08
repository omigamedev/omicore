//! The forms. Every entry's inputs are declared once: their names, titles, defaults, ranges and
//! when they show. The entries read their inputs through [`Params`], which checks each value
//! against its declaration, and the plugin's `plugin.json` is written from the same declarations
//! (`cargo run -p <plugin> --example <plugin>-manifest`), so the form SolidCraft draws and the checks the
//! plugin makes cannot drift apart.

use crate::Failure;
use serde_json::{json, Map, Value};

/// One choice of a dropdown.
#[derive(Clone, Debug)]
pub struct Opt {
    pub value: &'static str,
    pub title: &'static str,
    /// An SVG in SolidCraft's icon subset, in the package (`x-solidcraft-icon`): drawn beside the
    /// title when every option of the choice has one.
    pub icon: Option<&'static str>,
    /// A picture of the option, a PNG or JPEG in the package (`x-solidcraft-image`): the list
    /// shows it beside the title, and larger for the highlighted option.
    pub image: Option<&'static str>,
    /// The text shown when the pointer rests on the option (its `description`); empty for none.
    pub tip: &'static str,
}

pub const fn opt(value: &'static str, title: &'static str) -> Opt {
    Opt { value, title, icon: None, image: None, tip: "" }
}

impl Opt {
    /// An icon beside the title: an SVG in the package, in SolidCraft's icon subset.
    pub const fn icon(mut self, path: &'static str) -> Opt {
        self.icon = Some(path);
        self
    }

    /// A picture of the option: a PNG or JPEG in the package, at most 512 KiB and 1024 × 1024.
    pub const fn image(mut self, path: &'static str) -> Opt {
        self.image = Some(path);
        self
    }

    /// The text shown when the pointer rests on the option.
    pub const fn tip(mut self, tip: &'static str) -> Opt {
        self.tip = tip;
        self
    }
}

#[derive(Clone, Debug)]
pub enum Ty {
    /// A number from `min` to `max`; `open` leaves `min` itself out.
    Num { default: f64, min: f64, max: f64, open: bool },
    Int { default: u32, min: u32, max: u32 },
    Choice { default: &'static str, options: Vec<Opt> },
    Flag { default: bool },
    /// Geometry picked in the viewport, of the kinds in `accept`: one to `max` picks. A pick the
    /// form needs is `required`; an optional one with nothing picked is left out of the run.
    Pick { accept: &'static [&'static str], max: u32, required: bool },
    /// Text typed in a box, at most `max` characters: a label to engrave, a name.
    Text { default: &'static str, max: u32 },
}

/// When a field shows. A field that does not show is left out of the run, so it takes its default.
///
/// SolidCraft reads a controlling field that a script leaves out as missing, and a missing field
/// matches neither `Is`, `OneOf` nor `On`; [`Params`] reads it as its default. They agree when the
/// clause fails for the controller's default. A clause that holds for the default is written so
/// that a missing field passes it too, wherever it stands in the condition (inside an `All` or an
/// `Any` as well): [`When::NoneOf`] the other values for a choice ("the contact is the printed
/// spring", the default, is `NoneOf("contact", &["spring", "leaf"])`, so a script that sets the
/// spring's travel without naming the contact keeps it), and [`When::NotOff`] for a flag that
/// defaults to on (a mate's bore shows `NotOff("mate")`). [`dropped_when_left_out`] finds the
/// fields written otherwise.
#[derive(Clone, Debug)]
pub enum When {
    Is(&'static str, &'static str),
    OneOf(&'static str, &'static [&'static str]),
    /// The field is none of these: SolidCraft's `{"not": {"field": …, "in": […]}}`, which a missing
    /// field passes.
    NoneOf(&'static str, &'static [&'static str]),
    NonZero(&'static str),
    /// A flag that is on: `{"field": …, "eq": true}`, which a missing field fails. For a flag that
    /// defaults to off.
    On(&'static str),
    /// A flag that is not off: SolidCraft's `{"not": {"field": …, "eq": false}}`, which a missing
    /// field passes. For a flag that defaults to on.
    NotOff(&'static str),
    All(Vec<When>),
    /// At least one of them: SolidCraft's `{"any": [...]}`.
    Any(Vec<When>),
}

impl When {
    fn json(&self) -> Value {
        match self {
            When::Is(field, value) => json!({"field": field, "eq": value}),
            When::OneOf(field, values) => json!({"field": field, "in": values}),
            When::NoneOf(field, values) => json!({"not": {"field": field, "in": values}}),
            When::NonZero(field) => json!({"not": {"field": field, "eq": 0}}),
            When::On(field) => json!({"field": field, "eq": true}),
            When::NotOff(field) => json!({"not": {"field": field, "eq": false}}),
            When::All(all) => json!({"all": all.iter().map(When::json).collect::<Vec<_>>()}),
            When::Any(any) => json!({"any": any.iter().map(When::json).collect::<Vec<_>>()}),
        }
    }

    /// Whether the condition holds for `values`, read as [`Params`] reads them.
    fn holds(&self, entry: &Entry, values: &Value, depth: u8) -> bool {
        let read = |key: &str| entry.field(key).map(|f| f.value(entry, values, depth + 1));
        match self {
            When::Is(field, value) => read(field).is_some_and(|v| v.as_str() == Some(value)),
            When::OneOf(field, among) => read(field).is_some_and(|v| v.as_str().is_some_and(|s| among.contains(&s))),
            When::NoneOf(field, among) => !read(field).is_some_and(|v| v.as_str().is_some_and(|s| among.contains(&s))),
            When::NonZero(field) => read(field).is_some_and(|v| v.as_f64().is_some_and(|x| x != 0.0)),
            When::On(field) => read(field).is_some_and(|v| v.as_bool() == Some(true)),
            When::NotOff(field) => !read(field).is_some_and(|v| v.as_bool() == Some(false)),
            When::All(all) => all.iter().all(|w| w.holds(entry, values, depth)),
            When::Any(any) => any.iter().any(|w| w.holds(entry, values, depth)),
        }
    }

    /// Whether a clause of the condition holds for its controller's default but fails for the
    /// controller left out: an `Is`, `OneOf` or `On` that takes the default. SolidCraft fills in
    /// no defaults before it reads a condition, so a missing field matches neither `eq` nor `in`
    /// (`not` turns that over: `NoneOf`, `NonZero` and `NotOff` pass it). Such a clause hides the
    /// field from SolidCraft, where [`Params`] shows it, whenever the rest of the condition holds:
    /// in an `All` that fails at the defaults too, once a script gives the fields it also names.
    fn drops_left_out(&self, entry: &Entry) -> bool {
        let default = |field: &str| entry.field(field).map(Field::default);
        match self {
            When::Is(field, value) => default(field).is_some_and(|d| d.as_str() == Some(value)),
            When::OneOf(field, among) => default(field).is_some_and(|d| d.as_str().is_some_and(|s| among.contains(&s))),
            When::On(field) => default(field).is_some_and(|d| d.as_bool() == Some(true)),
            When::NoneOf(..) | When::NonZero(_) | When::NotOff(_) => false,
            When::All(all) | When::Any(all) => all.iter().any(|w| w.drops_left_out(entry)),
        }
    }

    /// Calls `f` with each field the condition names, clause by clause.
    fn controllers(&self, f: &mut dyn FnMut(&'static str)) {
        match self {
            When::Is(c, _) | When::OneOf(c, _) | When::NoneOf(c, _) | When::NonZero(c) | When::On(c) | When::NotOff(c) => f(c),
            When::All(all) | When::Any(all) => all.iter().for_each(|w| w.controllers(f)),
        }
    }

    /// What SolidCraft refuses in the condition of `entry`'s field `key`, clause by clause: a
    /// clause on a field the entry lacks or on one that is not a value (a pick), or on a value its
    /// field cannot take, which SolidCraft checks against the field's schema as it loads the
    /// manifest ("impossible condition value").
    fn impossible(&self, entry: &Entry, key: &str, out: &mut Vec<String>) {
        let at = format!("{}.{key}", entry.name);
        let Some((controller, field)) = (match self {
            When::Is(c, _) | When::OneOf(c, _) | When::NoneOf(c, _) | When::NonZero(c) | When::On(c) | When::NotOff(c) => Some((*c, entry.field(c))),
            When::All(all) | When::Any(all) => {
                all.iter().for_each(|w| w.impossible(entry, key, out));
                None
            }
        }) else {
            return;
        };
        let Some(field) = field else {
            out.push(format!("{at}: its condition names `{controller}`, which is no field of the entry"));
            return;
        };
        match (self, &field.ty) {
            (_, Ty::Pick { .. }) => out.push(format!("{at}: its condition names `{controller}`, a pick, which holds no value a condition can test")),
            (When::Is(_, value), ty) => impossible_choices(&at, controller, ty, &[value], out),
            (When::OneOf(_, values) | When::NoneOf(_, values), ty) => impossible_choices(&at, controller, ty, values, out),
            (When::NonZero(_), Ty::Num { min, max, open, .. }) if (if *open { *min >= 0.0 } else { *min > 0.0 }) || *max < 0.0 => {
                let range = match (*max < 0.0, *open) {
                    (true, _) => format!("at most {}", tidy(*max)),
                    (false, true) => format!("more than {}", tidy(*min)),
                    (false, false) => format!("at least {}", tidy(*min)),
                };
                out.push(format!("{at}: it shows when `{controller}` is not 0, but `{controller}` is {range}, so it is never 0"));
            }
            (When::NonZero(_), Ty::Int { min, .. }) if *min > 0 => {
                out.push(format!("{at}: it shows when `{controller}` is not 0, but `{controller}` is at least {min}, so it is never 0"));
            }
            (When::NonZero(_), Ty::Choice { .. } | Ty::Flag { .. } | Ty::Text { .. }) => out.push(format!("{at}: it shows when `{controller}` is not 0, but `{controller}` is not a number")),
            (When::On(_) | When::NotOff(_), Ty::Num { .. } | Ty::Int { .. } | Ty::Choice { .. } | Ty::Text { .. }) => {
                out.push(format!("{at}: it shows when `{controller}` is on or off, but `{controller}` is not a flag"));
            }
            _ => {}
        }
    }

    /// Whether the condition holds as SolidCraft reads `values`, in a form or in a script's call:
    /// a field missing from them, or hidden by its own condition, matches neither `eq` nor `in`,
    /// and `not` turns that over.
    fn holds_as_read(&self, entry: &Entry, values: &Value, depth: u8) -> bool {
        let read = |key: &str| entry.field(key).filter(|f| f.shows_as_read(entry, values, depth + 1)).and_then(|_| values.get(key)).filter(|v| !v.is_null());
        let among = |key: &str, among: &[&str]| read(key).is_some_and(|v| v.as_str().is_some_and(|s| among.contains(&s)));
        match self {
            When::Is(key, value) => among(key, &[value]),
            When::OneOf(key, values) => among(key, values),
            When::NoneOf(key, values) => !among(key, values),
            When::NonZero(key) => !read(key).is_some_and(|v| v.as_f64() == Some(0.0)),
            When::On(key) => read(key).is_some_and(|v| v.as_bool() == Some(true)),
            When::NotOff(key) => !read(key).is_some_and(|v| v.as_bool() == Some(false)),
            When::All(all) => all.iter().all(|w| w.holds_as_read(entry, values, depth)),
            When::Any(any) => any.iter().any(|w| w.holds_as_read(entry, values, depth)),
        }
    }

    /// The condition as an edit's entry writes it into the manifest ([`lenient`]). It holds
    /// wherever this one does in a form, where every field that shows has a value; and SolidCraft
    /// reads it as holding for a script that leaves out the fields it names, so that the script's
    /// input reaches the edit, which takes those fields from the record. Each part that a missing
    /// field fails (`Is`, `OneOf`, `On`) becomes its complement (the choice's other values, or
    /// `NotOff`), which a missing field passes, joined with the condition its field shows under: a
    /// form leaves out a field its own condition hides, which the part failed too.
    pub fn lenient(&self, entry: &Entry) -> When {
        self.lenient_at(entry, 0)
    }

    fn lenient_at(&self, entry: &Entry, depth: u8) -> When {
        // `part`, with the condition the field `key` itself shows under.
        let shown = |key: &str, part: When| match entry.field(key).and_then(|f| f.when.as_ref()).filter(|_| depth < 8) {
            Some(own) => own.lenient_at(entry, depth + 1).and(part),
            None => part,
        };
        // The values of the choice `key` other than `among`. A manifest is written once a build,
        // so the list may live as long as the program.
        let others = |key: &str, among: &[&str]| -> Option<&'static [&'static str]> {
            match &entry.field(key)?.ty {
                Ty::Choice { options, .. } => Some(Box::leak(options.iter().map(|o| o.value).filter(|v| !among.contains(v)).collect::<Vec<_>>().into_boxed_slice())),
                _ => None,
            }
        };
        let lenient = match self {
            When::Is(key, value) => others(key, &[value]).map(|rest| shown(key, When::NoneOf(key, rest))),
            When::OneOf(key, values) => others(key, values).map(|rest| shown(key, When::NoneOf(key, rest))),
            When::On(key) => Some(shown(key, When::NotOff(key))),
            When::All(all) => Some(When::All(all.iter().map(|w| w.lenient_at(entry, depth)).collect())),
            When::Any(any) => Some(When::Any(any.iter().map(|w| w.lenient_at(entry, depth)).collect())),
            When::NoneOf(..) | When::NonZero(_) | When::NotOff(_) => None,
        };
        lenient.map_or_else(|| self.clone(), When::flat)
    }

    /// The condition with every `All` inside an `All` spread out into it, each part once.
    fn flat(self) -> When {
        let When::All(all) = self else { return self };
        let mut out: Vec<When> = Vec::new();
        for w in all {
            let parts = match w.flat() {
                When::All(inner) => inner,
                other => vec![other],
            };
            for part in parts {
                if !out.iter().any(|o| o.json() == part.json()) {
                    out.push(part);
                }
            }
        }
        if out.len() == 1 {
            out.remove(0)
        } else {
            When::All(out)
        }
    }

    /// The parts of the condition that keep it from holding for `values`, as [`Params`] reads
    /// them: each failing part of an `All`, every part of an `Any` that fails.
    fn failing<'w>(&'w self, entry: &Entry, values: &Value, out: &mut Vec<&'w When>) {
        match self {
            When::All(all) => all.iter().filter(|w| !w.holds(entry, values, 0)).for_each(|w| w.failing(entry, values, out)),
            When::Any(any) => {
                if !self.holds(entry, values, 0) {
                    any.iter().for_each(|w| w.failing(entry, values, out));
                }
            }
            part => {
                if !part.holds(entry, values, 0) {
                    out.push(part);
                }
            }
        }
    }

    /// The field a single condition names (none for `All` and `Any`).
    fn key(&self) -> Option<&'static str> {
        match self {
            When::Is(key, _) | When::OneOf(key, _) | When::NoneOf(key, _) | When::NonZero(key) | When::On(key) | When::NotOff(key) => Some(key),
            When::All(_) | When::Any(_) => None,
        }
    }

    /// What a single condition asks of its field, in words: "fit is custom".
    fn wants(&self, entry: &Entry) -> String {
        let either = |values: &[&str]| match values {
            [] => "nothing".to_string(),
            [one] => (*one).to_string(),
            [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
        };
        match self {
            When::Is(key, value) => format!("{key} is {value}"),
            When::OneOf(key, values) => format!("{key} is {}", either(values)),
            When::NoneOf(key, values) => match entry.field(key).map(|f| &f.ty) {
                Some(Ty::Choice { options, .. }) => format!("{key} is {}", either(&options.iter().map(|o| o.value).filter(|v| !values.contains(v)).collect::<Vec<_>>())),
                _ => format!("{key} is not {}", either(values)),
            },
            When::NonZero(key) => format!("{key} is not 0"),
            When::On(key) | When::NotOff(key) => format!("{key} is true"),
            When::All(_) | When::Any(_) => String::new(),
        }
    }

    /// `self` or `other`, or both.
    pub fn or(self, other: When) -> When {
        match self {
            When::Any(mut any) => {
                any.push(other);
                When::Any(any)
            }
            first => When::Any(vec![first, other]),
        }
    }

    /// `self` and `other` both.
    pub fn and(self, other: When) -> When {
        match self {
            When::All(mut all) => {
                all.push(other);
                When::All(all)
            }
            first => When::All(vec![first, other]),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Field {
    pub key: &'static str,
    pub title: &'static str,
    pub ty: Ty,
    pub help: &'static str,
    /// A page that explains the field further (`x-solidcraft-help`), an https URL.
    pub link: Option<&'static str>,
    pub section: Option<&'static str>,
    pub when: Option<When>,
}

impl Field {
    fn new(key: &'static str, title: &'static str, ty: Ty) -> Field {
        Field { key, title, ty, help: "", link: None, section: None, when: None }
    }

    /// The text shown when the pointer rests on the field.
    pub fn help(mut self, help: &'static str) -> Field {
        self.help = help;
        self
    }

    /// A page that explains more than the help: the form shows a "More about this field" link
    /// under the field. SolidCraft takes an https URL whose host is a domain name.
    pub fn link(mut self, url: &'static str) -> Field {
        debug_assert!(url.starts_with("https://") && !url.contains(char::is_whitespace), "{}: {url} is not an https link", self.key);
        self.link = Some(url);
        self
    }

    /// Starts a section with this heading at this field.
    pub fn section(mut self, heading: &'static str) -> Field {
        self.section = Some(heading);
        self
    }

    pub fn when(mut self, when: When) -> Field {
        self.when = Some(match self.when.take() {
            Some(first) => first.and(when),
            None => when,
        });
        self
    }

    /// A pick the form can run without: nothing picked leaves the input out, and the entry takes
    /// its own default (every visible body, say).
    pub fn optional(mut self) -> Field {
        if let Ty::Pick { required, .. } = &mut self.ty {
            *required = false;
        }
        self
    }

    /// Whether the form needs the field filled: a pick that is not optional.
    pub fn required(&self) -> bool {
        matches!(self.ty, Ty::Pick { required: true, .. })
    }

    /// Another title for the same field.
    pub fn titled(mut self, title: &'static str) -> Field {
        self.title = title;
        self
    }

    /// Another default for the same field.
    pub fn starting(mut self, value: f64) -> Field {
        match &mut self.ty {
            Ty::Num { default, .. } => *default = value,
            Ty::Int { default, .. } => *default = value as u32,
            _ => {}
        }
        self
    }

    /// Another option chosen by default, for a choice that offers it.
    pub fn choosing(mut self, value: &'static str) -> Field {
        if let Ty::Choice { default, options } = &mut self.ty {
            if options.iter().any(|o| o.value == value) {
                *default = value;
            }
        }
        self
    }

    fn default(&self) -> Value {
        match &self.ty {
            Ty::Num { default, .. } => json!(default),
            Ty::Int { default, .. } => json!(default),
            Ty::Choice { default, .. } => json!(default),
            Ty::Flag { default } => json!(default),
            Ty::Pick { .. } => Value::Null,
            Ty::Text { default, .. } => json!(default),
        }
    }

    /// Whether the field shows for `values`. A field that does not show is not an input: the form
    /// leaves it out, and one given all the same (by a script, or kept from before an edit hid it)
    /// is not read.
    fn shows(&self, entry: &Entry, values: &Value, depth: u8) -> bool {
        // Conditions never loop; the depth only bounds a mistake.
        depth > 8 || self.when.as_ref().is_none_or(|w| w.holds(entry, values, depth))
    }

    /// Whether the field shows as SolidCraft reads `values` ([`When::holds_as_read`]): what a form
    /// draws, and what a call keeps.
    fn shows_as_read(&self, entry: &Entry, values: &Value, depth: u8) -> bool {
        depth > 8 || self.when.as_ref().is_none_or(|w| w.holds_as_read(entry, values, depth))
    }

    /// The field's value: the one given, when the field shows and has one, else its default.
    fn value(&self, entry: &Entry, values: &Value, depth: u8) -> Value {
        match values.get(self.key).filter(|v| !v.is_null()) {
            Some(v) if self.shows(entry, values, depth) => v.clone(),
            _ => self.default(),
        }
    }

    /// The field's JSON Schema, without what places it in a form.
    pub(crate) fn base(&self) -> Value {
        let mut out = match &self.ty {
            Ty::Num { default, min, max, open } => {
                let mut v = json!({"type": "number", "title": self.title, "default": tidy(*default)});
                v[if *open { "exclusiveMinimum" } else { "minimum" }] = tidy(*min);
                if max.is_finite() {
                    v["maximum"] = tidy(*max);
                }
                v
            }
            Ty::Int { default, min, max } => json!({"type": "integer", "title": self.title, "default": default, "minimum": min, "maximum": max}),
            Ty::Choice { default, options } => {
                let one_of: Vec<Value> = options
                    .iter()
                    .map(|o| {
                        let mut v = json!({"const": o.value, "title": o.title});
                        if !o.tip.is_empty() {
                            v["description"] = json!(o.tip);
                        }
                        if let Some(icon) = o.icon {
                            v["x-solidcraft-icon"] = json!(icon);
                        }
                        if let Some(image) = o.image {
                            v["x-solidcraft-image"] = json!(image);
                        }
                        v
                    })
                    .collect();
                json!({"type": "string", "title": self.title, "default": default, "oneOf": one_of})
            }
            Ty::Flag { default } => json!({"type": "boolean", "title": self.title, "default": default}),
            Ty::Pick { accept, max, .. } => json!({"type": "array", "title": self.title, "minItems": 1, "maxItems": max, "x-solidcraft-selection": {"version": 1, "accept": accept}}),
            Ty::Text { default, max } => json!({"type": "string", "title": self.title, "default": default, "maxLength": max}),
        };
        if !self.help.is_empty() {
            out["description"] = json!(self.help);
        }
        if let Some(url) = self.link {
            out["x-solidcraft-help"] = json!(url);
        }
        out
    }

    /// The field's JSON Schema as its form has it: what it is, and what places it.
    pub fn schema(&self) -> Value {
        let mut out = self.base();
        if let Some(o) = out.as_object_mut() {
            o.extend(self.placing());
        }
        out
    }

    /// What places the field in a form: its heading and its condition.
    pub(crate) fn placing(&self) -> Map<String, Value> {
        let mut out = Map::new();
        if let Some(heading) = self.section {
            out.insert("x-solidcraft-section".into(), json!(heading));
        }
        if let Some(when) = &self.when {
            out.insert("x-solidcraft-visible-when".into(), when.json());
        }
        out
    }
}

/// Whole numbers print without a fraction.
fn tidy(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

pub fn num(key: &'static str, title: &'static str, default: f64, min: f64, max: f64) -> Field {
    Field::new(key, title, Ty::Num { default, min, max, open: false })
}

/// A number that must be more than `min`.
pub fn above(key: &'static str, title: &'static str, default: f64, min: f64, max: f64) -> Field {
    Field::new(key, title, Ty::Num { default, min, max, open: true })
}

pub fn int(key: &'static str, title: &'static str, default: u32, min: u32, max: u32) -> Field {
    Field::new(key, title, Ty::Int { default, min, max })
}

pub fn choice(key: &'static str, title: &'static str, default: &'static str, options: &[Opt]) -> Field {
    Field::new(key, title, Ty::Choice { default, options: options.to_vec() })
}

pub fn flag(key: &'static str, title: &'static str, default: bool) -> Field {
    Field::new(key, title, Ty::Flag { default })
}

/// Text typed in a box, at most `max` characters.
pub fn text(key: &'static str, title: &'static str, default: &'static str, max: u32) -> Field {
    Field::new(key, title, Ty::Text { default, max })
}

/// One pick in the viewport, of the kinds in `accept`.
pub fn pick(key: &'static str, title: &'static str, accept: &'static [&'static str]) -> Field {
    picks(key, title, accept, 1)
}

/// One to `max` picks in the viewport, of the kinds in `accept`: a click adds one, and clicking it
/// again takes it out.
pub fn picks(key: &'static str, title: &'static str, accept: &'static [&'static str], max: u32) -> Field {
    Field::new(key, title, Ty::Pick { accept, max: max.max(1), required: true })
}

/// The fields of `entry` whose values a script loses when it leaves out a field that controls
/// them: a clause of the field's condition holds for its controller's default, as [`Params`]
/// reads a field left out, but SolidCraft reads that controller as missing and hides the field
/// (see [`When`]). Clause by clause, since SolidCraft fills in no defaults: `All(Is("kind",
/// "stepped"), OneOf("segments", ["2", "3"]))` with 3 segments by default drops the segment a
/// script gives with its kind but not its count, though it hides the segment at the defaults.
/// Write such a clause as [`When::NoneOf`] the other values, or [`When::NotOff`] its flag.
///
/// And every field the plugin reads from a script that SolidCraft drops from it ([`as_sent`]),
/// playing each script that gives the field and leaves out each of its condition's fields or
/// gives it each of its values: a field whose controller SolidCraft hands over though the plugin
/// reads it hidden (its own controller left out) is found so too. A plugin's tests check that
/// none of its entries has one.
pub fn dropped_when_left_out(entry: &Entry) -> Vec<&'static str> {
    let lost = lost_from_scripts(entry);
    entry.fields.iter().filter(|f| f.when.as_ref().is_some_and(|w| w.drops_left_out(entry)) || lost.contains(&f.key)).map(|f| f.key).collect()
}

/// What SolidCraft hands `entry` of a script's `params`, as it reads the form's conditions
/// (`x-solidcraft-visible-when`; craft-plugin's `visible_values`): a field whose condition fails
/// is dropped, each condition read once the fields it names are settled, so a field dropped is
/// missing to the fields it controls. A missing field matches no `eq` and no `in`, and `not`
/// turns that over; a pick (a list) matches neither. SolidCraft fills in no defaults first.
pub fn as_sent(entry: &Entry, params: &Value) -> Value {
    /// Every field a condition names.
    fn named(c: &Value, out: &mut Vec<String>) {
        out.extend(c.get("field").and_then(Value::as_str).map(str::to_owned));
        for inner in ["all", "any"].iter().filter_map(|k| c.get(*k).and_then(Value::as_array)).flatten().chain(c.get("not")) {
            named(inner, out);
        }
    }
    /// Whether the condition holds for the scalar `values` there are.
    fn holds(c: &Value, values: &Map<String, Value>) -> bool {
        let same = |a: &Value, b: &Value| a == b || a.as_f64().zip(b.as_f64()).is_some_and(|(x, y)| x == y);
        if let Some(all) = c.get("all").and_then(Value::as_array) {
            return all.iter().all(|c| holds(c, values));
        }
        if let Some(any) = c.get("any").and_then(Value::as_array) {
            return any.iter().any(|c| holds(c, values));
        }
        if let Some(not) = c.get("not") {
            return !holds(not, values);
        }
        let given = c.get("field").and_then(Value::as_str).and_then(|f| values.get(f));
        match (c.get("eq"), c.get("in").and_then(Value::as_array)) {
            (Some(eq), _) => given.is_some_and(|v| same(v, eq)),
            (_, Some(among)) => given.is_some_and(|v| among.iter().any(|a| same(v, a))),
            _ => false,
        }
    }
    let mut values = params.as_object().cloned().unwrap_or_default();
    let mut left: Vec<(&str, Value, Vec<String>)> = entry
        .fields
        .iter()
        .filter_map(|f| {
            let c = f.when.as_ref()?.json();
            let mut names = Vec::new();
            named(&c, &mut names);
            Some((f.key, c, names))
        })
        .collect();
    // Controllers first; conditions that loop, which SolidCraft refuses, are left as they are.
    while let Some(ready) = left.iter().position(|(_, _, names)| names.iter().all(|n| !left.iter().any(|(k, _, _)| k == n))) {
        let (key, c, _) = left.remove(ready);
        let scalars: Map<String, Value> = values.iter().filter(|(_, v)| !v.is_array() && !v.is_object()).map(|(k, v)| (k.clone(), v.clone())).collect();
        if !holds(&c, &scalars) {
            values.remove(key);
        }
    }
    Value::Object(values)
}

/// The fields of `entry` that [`Params`] reads from some script and SolidCraft drops from it
/// ([`as_sent`]): each field with a condition, given, under every combination of its condition's
/// fields, each left out or given each of its values (a choice's options, a flag's two, a
/// number's least and most, a text's default and nothing).
fn lost_from_scripts(entry: &Entry) -> Vec<&'static str> {
    let candidates = |f: &Field| -> Vec<Value> {
        let mut out = vec![Value::Null];
        match &f.ty {
            Ty::Choice { options, .. } => out.extend(options.iter().map(|o| json!(o.value))),
            Ty::Flag { .. } => out.extend([json!(true), json!(false)]),
            Ty::Num { min, max, .. } => out.extend([json!(min), json!(max)].into_iter().filter(|v| v.as_f64().is_some())),
            Ty::Int { min, max, .. } => out.extend([json!(min), json!(max)]),
            Ty::Text { default, .. } => {
                out.push(json!(default));
                if !default.is_empty() {
                    out.push(json!(""));
                }
            }
            Ty::Pick { .. } => {}
        }
        out
    };
    let mut lost = Vec::new();
    for field in entry.fields.iter() {
        let Some(when) = &field.when else { continue };
        let mut controllers: Vec<&Field> = Vec::new();
        when.controllers(&mut |key| {
            if let Some(c) = entry.field(key).filter(|c| !controllers.iter().any(|k| k.key == c.key)) {
                controllers.push(c);
            }
        });
        let own = match &field.ty {
            Ty::Pick { .. } => json!([]),
            _ => field.default(),
        };
        let choices: Vec<Vec<Value>> = controllers.iter().map(|c| candidates(c)).collect();
        let mut at = vec![0usize; choices.len()];
        loop {
            let mut script = json!({ field.key: own.clone() });
            for (k, c) in controllers.iter().enumerate() {
                if !choices[k][at[k]].is_null() {
                    script[c.key] = choices[k][at[k]].clone();
                }
            }
            if Params::check(entry, &script).is_ok_and(|p| p.given(field.key)) && as_sent(entry, &script).get(field.key).is_none() {
                lost.push(field.key);
                break;
            }
            // The next combination.
            let Some(k) = (0..at.len()).find(|&k| at[k] + 1 < choices[k].len()) else { break };
            at[k] += 1;
            at[..k].iter_mut().for_each(|i| *i = 0);
        }
    }
    lost
}

/// The values of `values` that the field `controller`, of type `ty`, cannot take, said at `at`:
/// those that are none of a choice's options, or longer than a text's most, or all of them when
/// it is neither.
fn impossible_choices(at: &str, controller: &str, ty: &Ty, values: &[&str], out: &mut Vec<String>) {
    match ty {
        Ty::Choice { options, .. } => {
            let all: Vec<&str> = options.iter().map(|o| o.value).collect();
            for value in values.iter().filter(|v| !all.contains(v)) {
                out.push(format!("{at}: its condition names `{controller}` as \"{value}\", which is none of its options ({})", all.join(", ")));
            }
        }
        Ty::Text { max, .. } => {
            for value in values.iter().filter(|v| v.chars().count() > *max as usize) {
                out.push(format!("{at}: its condition names `{controller}` as \"{value}\", longer than the {max} characters it takes"));
            }
        }
        _ => out.push(format!("{at}: its condition names `{controller}` as {}, but `{controller}` is not a choice", values.iter().map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(" or "))),
    }
}

/// The conditions of `entry` that SolidCraft refuses to load a manifest with, each said as what
/// is wrong: a clause on a field the entry lacks or on a pick, or on a value its field cannot
/// take, an "impossible condition value": `Is`, `OneOf` or `NoneOf` naming a value that is none
/// of a choice's options (or any value of a field that is not a choice), `NonZero` on a number
/// that is never 0 (its least is above it: `above(…, 0.0, …)` too) or on a field that is not a
/// number, `On` or `NotOff` on a field that is not a flag. [`crate::manifest::manifest`] refuses
/// entries that have any, so a plugin's build and tests fail before SolidCraft would.
pub fn impossible_conditions(entry: &Entry) -> Vec<String> {
    let mut out = Vec::new();
    for field in &entry.fields {
        if let Some(when) = &field.when {
            when.impossible(entry, field.key, &mut out);
        }
    }
    out
}

/// `entry` as an edit writes it into the manifest, every condition [`When::lenient`]: SolidCraft
/// hands the edit each input a script gives, whatever the script leaves to the record, and the
/// form shows what it showed. (An entry with a dialog hook still loses such an input: SolidCraft
/// gives a field the script leaves out its default before it reads the conditions.)
pub fn lenient(entry: &Entry) -> Entry {
    let mut out = entry.clone();
    for field in &mut out.fields {
        field.when = field.when.as_ref().map(|w| w.lenient(entry));
    }
    out
}

/// A condition that keeps an input from being read: the field it names, what it asks of the field,
/// and what the field is.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub field: &'static str,
    pub wants: String,
    pub is: String,
}

/// Why the input `key` goes unread for `values`, as [`Params`] reads them, when fields that the
/// call `given` leaves out are the reason: each failing condition on a field that `given` does not
/// hold and that shows itself, as SolidCraft reads `values`. Empty when the field shows, or when
/// the call's own inputs hide it. A form's call holds every field that shows, so only a script's
/// can be held back so: an edit's, whose fields left out are the record's.
pub fn held_back(entry: &Entry, key: &str, given: &Value, values: &Value) -> Vec<Held> {
    let Some(field) = entry.field(key) else { return Vec::new() };
    let Some(when) = field.when.as_ref().filter(|_| !field.shows(entry, values, 0)) else { return Vec::new() };
    let mut parts = Vec::new();
    when.failing(entry, values, &mut parts);
    let mut out: Vec<Held> = Vec::new();
    for part in parts {
        let Some(controller) = part.key().and_then(|k| entry.field(k)) else { continue };
        // A pick is left out of a form that Edit opens, and is the call's to give.
        if matches!(controller.ty, Ty::Pick { .. }) || given.get(controller.key).is_some_and(|v| !v.is_null()) || !controller.shows_as_read(entry, values, 0) {
            continue;
        }
        let is = match controller.value(entry, values, 0) {
            Value::String(s) => s,
            other => other.to_string(),
        };
        let held = Held { field: controller.key, wants: part.wants(entry), is };
        if !out.contains(&held) {
            out.push(held);
        }
    }
    out
}

/// The largest length a field takes, mm.
pub const FAR: f64 = 10_000.0;

/// One command of the plugin.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: &'static str,
    /// Its title in menus and on its form.
    pub title: &'static str,
    /// The short label under its own ribbon button.
    pub ribbon: &'static str,
    /// The ribbon button whose menu lists it.
    pub group: &'static str,
    pub icon: &'static str,
    /// A long job: up to ten minutes, with a progress row and no live preview.
    pub job: bool,
    /// Reads the design only (Edit gear, which opens another entry's form).
    pub read: bool,
    /// Its form asks the plugin's dialog hook for its fields' defaults and hints as it opens and as
    /// its values change (`dialog_hook`, capability `dialog@0.1`); scripts' omitted inputs take
    /// the hook's defaults too.
    pub hook: bool,
    pub fields: Vec<Field>,
}

impl Entry {
    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.key == key)
    }
}

/// An entry's inputs, checked against its declaration.
pub struct Params<'a> {
    entry: &'a Entry,
    values: &'a Value,
}

impl<'a> Params<'a> {
    /// Checks every input given against the entry's fields: its type, and its range or choices.
    /// Inputs the entry does not declare are left alone (Edit gear's `op`), and so is one whose
    /// field does not show, which is not read.
    pub fn check(entry: &'a Entry, values: &'a Value) -> Result<Params<'a>, Failure> {
        for field in &entry.fields {
            let Some(v) = values.get(field.key).filter(|v| !v.is_null()) else { continue };
            if !field.shows(entry, values, 0) {
                continue;
            }
            let refuse = |why: String| Err(Failure::Input(field.key, why));
            match &field.ty {
                Ty::Num { min, max, open, .. } => {
                    let Some(x) = v.as_f64().filter(|x| x.is_finite()) else { return refuse("must be a number".into()) };
                    let low = if *open { x > *min } else { x >= *min };
                    if !(low && x <= *max) {
                        let from = if *open { format!("more than {}", tidy(*min)) } else { format!("at least {}", tidy(*min)) };
                        return refuse(if max.is_finite() { format!("must be {from} and at most {}", tidy(*max)) } else { format!("must be {from}") });
                    }
                }
                Ty::Int { min, max, .. } => match whole(v) {
                    Some(x) if (*min..=*max).contains(&x) => {}
                    Some(_) => return refuse(format!("must be {min} to {max}")),
                    None => return refuse("must be a whole number".into()),
                },
                Ty::Choice { options, .. } => {
                    if !v.as_str().is_some_and(|s| options.iter().any(|o| o.value == s)) {
                        let all: Vec<&str> = options.iter().map(|o| o.value).collect();
                        return refuse(format!("must be one of: {}", all.join(", ")));
                    }
                }
                Ty::Flag { .. } => {
                    if !v.is_boolean() {
                        return refuse("must be true or false".into());
                    }
                }
                Ty::Pick { max, .. } => {
                    let Some(picked) = v.as_array() else { return refuse("must be a list of picks".into()) };
                    if picked.len() > *max as usize {
                        return refuse(format!("takes at most {max} picks; {} were given", picked.len()));
                    }
                }
                Ty::Text { max, .. } => {
                    let Some(s) = v.as_str() else { return refuse("must be text".into()) };
                    if s.chars().count() > *max as usize {
                        return refuse(format!("takes at most {max} characters; it has {}", s.chars().count()));
                    }
                }
            }
        }
        Ok(Params { entry, values })
    }

    fn field(&self, key: &str) -> &Field {
        self.entry.field(key).unwrap_or_else(|| panic!("{} has no input `{key}`", self.entry.name))
    }

    /// The input as given, when its field shows.
    fn read(&self, key: &str) -> Option<&Value> {
        let field = self.field(key);
        self.values.get(key).filter(|v| !v.is_null() && field.shows(self.entry, self.values, 0))
    }

    /// Whether the input was given (not left to its default).
    pub fn given(&self, key: &str) -> bool {
        self.read(key).is_some()
    }

    pub fn num(&self, key: &str) -> f64 {
        match (&self.field(key).ty, self.read(key).and_then(Value::as_f64)) {
            (_, Some(x)) => x,
            (Ty::Num { default, .. }, None) => *default,
            (Ty::Int { default, .. }, None) => f64::from(*default),
            _ => panic!("`{key}` is not a number"),
        }
    }

    pub fn int(&self, key: &str) -> u32 {
        match (&self.field(key).ty, self.read(key).and_then(whole)) {
            (_, Some(x)) => x,
            (Ty::Int { default, .. }, None) => *default,
            _ => panic!("`{key}` is not a whole number"),
        }
    }

    pub fn choice(&self, key: &str) -> &str {
        match (&self.field(key).ty, self.read(key).and_then(Value::as_str)) {
            (_, Some(s)) => s,
            (Ty::Choice { default, .. }, None) => default,
            _ => panic!("`{key}` is not a choice"),
        }
    }

    pub fn flag(&self, key: &str) -> bool {
        match (&self.field(key).ty, self.read(key).and_then(Value::as_bool)) {
            (_, Some(b)) => b,
            (Ty::Flag { default }, None) => *default,
            _ => panic!("`{key}` is not a flag"),
        }
    }

    /// A text field's text: the one given, when its field shows, else its default.
    pub fn text(&self, key: &str) -> &str {
        match (&self.field(key).ty, self.read(key).and_then(Value::as_str)) {
            (Ty::Text { .. }, Some(s)) => s,
            (Ty::Text { default, .. }, None) => default,
            _ => panic!("`{key}` is not text"),
        }
    }

    /// An input the entry does not declare, as given.
    pub fn raw(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }

    pub fn entry(&self) -> &Entry {
        self.entry
    }
}

/// A whole number: a JSON integer, or a number with no fraction (`20.0`), as JSON Schema counts
/// integers.
fn whole(v: &Value) -> Option<u32> {
    v.as_u64()
        .or_else(|| v.as_f64().filter(|x| x.fract() == 0.0 && *x >= 0.0 && *x <= f64::from(u32::MAX)).map(|x| x as u64))
        .and_then(|x| u32::try_from(x).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_pick_field_takes_one_to_its_most_picks() {
        let face = json!({"type": "face", "body": "Plate", "index": 0, "point": [1.0, 2.0, 3.0]});
        let e = Entry { fields: vec![picks("faces", "Faces", &["face"], 3)], ..sample() };
        assert_eq!(e.fields[0].base()["maxItems"], json!(3));
        assert_eq!(e.fields[0].base()["minItems"], json!(1));
        assert!(Params::check(&e, &json!({"faces": [face.clone(), face.clone(), face.clone()]})).is_ok());
        for bad in [json!({"faces": [face.clone(), face.clone(), face.clone(), face.clone()]}), json!({"faces": "Plate"})] {
            assert!(matches!(Params::check(&e, &bad), Err(Failure::Input("faces", _))), "{bad}");
        }
        // One pick replaces the last.
        assert_eq!(pick("gear", "Gear", &["body"]).base()["maxItems"], json!(1));
        // A pick is needed unless it is optional; an optional one left out is not given.
        assert!(e.fields[0].required());
        let optional = Entry { fields: vec![picks("bodies", "Bodies", &["body"], 8).optional()], ..sample() };
        assert!(!optional.fields[0].required());
        let empty = json!({});
        let p = Params::check(&optional, &empty).unwrap();
        assert!(!p.given("bodies") && p.raw("bodies").is_none());
    }

    #[test]
    fn a_text_field_takes_text_up_to_its_length() {
        let e = Entry { fields: vec![text("label", "Label", "DECK", 12), choice("show", "Show", "yes", &[opt("yes", "Yes"), opt("no", "No")]), text("note", "Note", "", 8).when(When::Is("show", "no"))], ..sample() };
        assert_eq!(e.fields[0].base(), json!({"type": "string", "title": "Label", "default": "DECK", "maxLength": 12}));
        let empty = json!({});
        assert_eq!(Params::check(&e, &empty).unwrap().text("label"), "DECK");
        let given = json!({"label": "BUGGY 1/10"});
        assert_eq!(Params::check(&e, &given).unwrap().text("label"), "BUGGY 1/10");
        for bad in [json!({"label": 5}), json!({"label": "THIRTEEN CHARS"})] {
            assert!(matches!(Params::check(&e, &bad), Err(Failure::Input("label", _))), "{bad}");
        }
        // Twelve characters, however many bytes they take.
        assert!(Params::check(&e, &json!({"label": "ÉÉÉÉÉÉÉÉÉÉÉÉ"})).is_ok());
        // A hidden one is its default, and not checked.
        let hidden = json!({"note": "far too long a note"});
        assert_eq!(Params::check(&e, &hidden).unwrap().text("note"), "");
    }

    #[test]
    fn inputs_take_their_defaults_and_are_checked_against_their_fields() {
        let e = sample();
        let empty = json!({});
        let p = Params::check(&e, &empty).unwrap();
        assert_eq!((p.int("teeth"), p.num("module"), p.choice("bore_shape"), p.flag("joints")), (20, 2.0, "round", true));
        assert!(!p.given("teeth"));
        let given = json!({"teeth": 24.0, "module": 1.5, "bore": 8, "bore_shape": "hex", "joints": false, "op": "3"});
        let p = Params::check(&e, &given).unwrap();
        assert_eq!((p.int("teeth"), p.num("module"), p.choice("bore_shape"), p.flag("joints")), (24, 1.5, "hex", false));
        assert_eq!(p.raw("op"), Some(&json!("3")));
        for (bad, field) in [
            (json!({"teeth": 5}), "teeth"),
            (json!({"teeth": 20.5}), "teeth"),
            (json!({"teeth": "many"}), "teeth"),
            (json!({"module": 0.01}), "module"),
            (json!({"module": "big"}), "module"),
            (json!({"thickness": 0}), "thickness"),
            (json!({"bore": 8, "bore_shape": "star"}), "bore_shape"),
            (json!({"joints": 1}), "joints"),
        ] {
            match Params::check(&e, &bad) {
                Err(Failure::Input(f, _)) => assert_eq!(f, field, "{bad}"),
                other => panic!("{bad}: {:?}", other.map(|_| ())),
            }
        }
        let Err(Failure::Input(_, why)) = Params::check(&e, &json!({"thickness": 0})) else { panic!() };
        assert_eq!(why, "must be more than 0 and at most 10000");
    }

    #[test]
    fn a_field_can_show_when_any_of_several_conditions_holds() {
        let shown = When::Any(vec![When::Is("type", "nut"), When::All(vec![When::Is("type", "pilot"), When::Is("screw", "metric")])]);
        assert_eq!(shown.json(), json!({"any": [{"field": "type", "eq": "nut"}, {"all": [{"field": "type", "eq": "pilot"}, {"field": "screw", "eq": "metric"}]}]}));
        let types = [opt("nut", "Nut"), opt("pilot", "Pilot"), opt("slot", "Slot")];
        let screws = [opt("pt30", "PT 3.0"), opt("metric", "Machine screw")];
        let e = Entry {
            fields: vec![choice("type", "Type", "nut", &types), choice("screw", "Screw", "pt30", &screws), num("size", "Size", 3.0, 2.0, 6.0).when(shown)],
            ..sample()
        };
        for (values, given) in [
            (json!({"type": "nut", "size": 4}), true),
            (json!({"type": "pilot", "screw": "metric", "size": 4}), true),
            (json!({"type": "pilot", "size": 4}), false),
            (json!({"type": "slot", "size": 4}), false),
        ] {
            assert_eq!(Params::check(&e, &values).unwrap().given("size"), given, "{values}");
        }
    }

    #[test]
    fn an_input_whose_field_does_not_show_is_not_read() {
        // The bore's shape shows only with a bore: without one it is the default whatever is
        // given, as the form would send it, and is not checked.
        let e = sample();
        let hidden = json!({"bore_shape": "hex"});
        let p = Params::check(&e, &hidden).unwrap();
        assert_eq!(p.choice("bore_shape"), "round");
        assert!(!p.given("bore_shape"));
        assert!(Params::check(&e, &json!({"bore_shape": "star"})).is_ok());
        let shown = json!({"bore": 5, "bore_shape": "hex"});
        assert_eq!(Params::check(&e, &shown).unwrap().choice("bore_shape"), "hex");
    }

    #[test]
    fn a_field_on_a_flag_that_defaults_to_on_is_written_as_not_off() {
        // A mate built by default: its bore shows unless the mate is turned off. SolidCraft drops
        // `{"field": "mate", "eq": true}`'s field when a script leaves `mate` out.
        let fields = |bore: When| vec![flag("mate", "Build the mate too", true), num("mate_bore", "Mate's bore (mm)", 0.0, 0.0, FAR).when(bore)];
        assert_eq!(dropped_when_left_out(&Entry { fields: fields(When::On("mate")), ..sample() }), ["mate_bore"]);
        let right = Entry { fields: fields(When::NotOff("mate")), ..sample() };
        assert!(dropped_when_left_out(&right).is_empty());
        assert!(dropped_when_left_out(&sample()).is_empty(), "a bore's shape hangs off a size that defaults to 0");
        assert_eq!(right.fields[1].schema()["x-solidcraft-visible-when"], json!({"not": {"field": "mate", "eq": false}}));
        // The plugin reads it as SolidCraft keeps it: with the mate left out or on, not off.
        let read = |values: Value| Params::check(&right, &values).unwrap().given("mate_bore");
        assert!(read(json!({"mate_bore": 5})) && read(json!({"mate": true, "mate_bore": 5})));
        assert!(!read(json!({"mate": false, "mate_bore": 5})));
    }

    #[test]
    fn a_field_shown_for_its_controllers_default_is_written_as_none_of_the_others() {
        let mut e = sample();
        e.fields.push(choice("kind", "Kind", "plain", &[opt("plain", "Plain"), opt("spring", "Spring"), opt("leaf", "Leaf")]));
        e.fields.push(num("travel", "Travel (mm)", 1.5, 0.0, 2.0).when(When::NoneOf("kind", &["spring", "leaf"])));
        let f = e.field("travel").unwrap();
        assert_eq!(f.schema()["x-solidcraft-visible-when"], json!({"not": {"field": "kind", "in": ["spring", "leaf"]}}));
        // The default kind, given or left out, shows it; another kind hides it.
        assert_eq!(Params::check(&e, &json!({"travel": 1.0})).unwrap().num("travel"), 1.0);
        assert_eq!(Params::check(&e, &json!({"kind": "plain", "travel": 1.0})).unwrap().num("travel"), 1.0);
        assert_eq!(Params::check(&e, &json!({"kind": "leaf", "travel": 1.0})).unwrap().num("travel"), 1.5);
    }

    #[test]
    fn fields_a_script_loses_by_leaving_their_controller_out_are_found() {
        let kinds = [opt("plain", "Plain"), opt("spring", "Spring")];
        let e = Entry {
            fields: vec![
                choice("kind", "Kind", "plain", &kinds),
                flag("mate", "Mate", true),
                // Shown at the defaults, but hidden by SolidCraft when `kind` or `mate` is left out.
                num("a", "A", 1.0, 0.0, 2.0).when(When::Is("kind", "plain")),
                num("b", "B", 1.0, 0.0, 2.0).when(When::On("mate")),
                // Shown alike both ways.
                num("c", "C", 1.0, 0.0, 2.0).when(When::NoneOf("kind", &["spring"])),
                // Hidden at the defaults: what SolidCraft does with it does not matter.
                num("d", "D", 1.0, 0.0, 2.0).when(When::Is("kind", "spring")),
                num("e", "E", 1.0, 0.0, 2.0).when(When::NonZero("bore")),
                num("bore", "Bore", 0.0, 0.0, 9.0),
            ],
            ..sample()
        };
        assert_eq!(dropped_when_left_out(&e), ["a", "b"]);
    }

    /// Choices and a flag that fields hang off: a shape that hangs off a size, a flat that hangs
    /// off the shape, and a depth that shows for either of two.
    fn controlled() -> Entry {
        let kinds = [opt("plain", "Plain"), opt("spring", "Spring"), opt("leaf", "Leaf")];
        let shapes = [opt("round", "Round"), opt("d", "D"), opt("hex", "Hexagon")];
        Entry {
            fields: vec![
                choice("kind", "Kind", "plain", &kinds),
                flag("mate", "Mate", false),
                num("bore", "Bore", 0.0, 0.0, 9.0),
                choice("shape", "Shape", "round", &shapes).when(When::NonZero("bore")),
                num("flat", "Flat", 4.0, 0.0, 9.0).when(When::NonZero("bore").and(When::OneOf("shape", &["d"]))),
                num("travel", "Travel", 1.0, 0.0, 2.0).when(When::Is("kind", "spring")),
                num("gap", "Gap", 0.3, 0.0, 2.0).when(When::On("mate")),
                num("depth", "Depth", 1.0, 0.0, 9.0).when(When::Is("kind", "leaf").or(When::On("mate"))),
                num("spare", "Spare", 1.0, 0.0, 9.0).when(When::NoneOf("kind", &["leaf"])),
            ],
            ..sample()
        }
    }

    #[test]
    fn an_edits_conditions_keep_what_a_script_gives_and_show_as_before_in_a_form() {
        let e = controlled();
        let eased = lenient(&e);
        let written = |key: &str| eased.field(key).unwrap().schema()["x-solidcraft-visible-when"].clone();
        // Each part a missing field fails becomes the others, which a missing field passes; a flat
        // that hangs off a shape hangs off the shape's own condition too.
        assert_eq!(written("travel"), json!({"not": {"field": "kind", "in": ["plain", "leaf"]}}));
        assert_eq!(written("gap"), json!({"not": {"field": "mate", "eq": false}}));
        assert_eq!(written("flat"), json!({"all": [{"not": {"field": "bore", "eq": 0}}, {"not": {"field": "shape", "in": ["round", "hex"]}}]}));
        assert_eq!(written("depth"), json!({"any": [{"not": {"field": "kind", "in": ["plain", "spring"]}}, {"not": {"field": "mate", "eq": false}}]}));
        // Those a missing field passes already are as they were.
        for key in ["shape", "spare"] {
            assert_eq!(written(key), e.field(key).unwrap().schema()["x-solidcraft-visible-when"], "{key}");
        }
        // A script that leaves out every field: SolidCraft keeps every input it gives.
        let none = json!({});
        assert!(eased.fields.iter().all(|f| f.shows_as_read(&eased, &none, 0)));
        assert!(e.fields.iter().any(|f| !f.shows_as_read(&e, &none, 0)), "the conditions as declared drop some");
        // A form, where every field has a value: each field shows as it did, whatever the values.
        for kind in ["plain", "spring", "leaf"] {
            for mate in [false, true] {
                for bore in [0.0, 5.0] {
                    for shape in ["round", "d", "hex"] {
                        let values = json!({"kind": kind, "mate": mate, "bore": bore, "shape": shape, "flat": 4.0, "travel": 1.0, "gap": 0.3, "depth": 1.0, "spare": 1.0});
                        for (declared, written) in e.fields.iter().zip(&eased.fields) {
                            assert_eq!(declared.shows_as_read(&e, &values, 0), written.shows_as_read(&eased, &values, 0), "{} at {values}", declared.key);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn an_input_held_back_by_the_fields_a_call_leaves_out_is_found() {
        let e = controlled();
        // The call's inputs laid over the recorded ones, and what holds back `key`'s.
        let held = |key: &str, given: Value, recorded: Value| {
            let mut values = recorded;
            values.as_object_mut().unwrap().extend(given.as_object().unwrap().clone());
            held_back(&e, key, &given, &values)
        };
        let by = |field: &'static str, wants: &str, is: &str| Held { field, wants: wants.into(), is: is.into() };
        // The travel of a plain kind, the kind left to the record, or to its default.
        assert_eq!(held("travel", json!({"travel": 1.5}), json!({"kind": "plain"})), [by("kind", "kind is spring", "plain")]);
        assert_eq!(held("travel", json!({"travel": 1.5}), json!({})), [by("kind", "kind is spring", "plain")]);
        // Read as given, or hidden by the call's own kind: nothing held it back.
        assert!(held("travel", json!({"travel": 1.5}), json!({"kind": "spring"})).is_empty());
        assert!(held("travel", json!({"kind": "leaf", "travel": 1.5}), json!({"kind": "spring"})).is_empty());
        // A flat without a bore: the bore holds it back, not the shape the bore hides.
        assert_eq!(held("flat", json!({"flat": 4.5}), json!({"bore": 0, "shape": "d"})), [by("bore", "bore is not 0", "0")]);
        assert_eq!(held("flat", json!({"flat": 4.5}), json!({"bore": 5, "shape": "round"})), [by("shape", "shape is d", "round")]);
        // Either of two: both are named.
        assert_eq!(held("depth", json!({"depth": 2}), json!({"kind": "plain", "mate": false})), [by("kind", "kind is leaf", "plain"), by("mate", "mate is true", "false")]);
        // A form's call holds every field that shows: none of its inputs is held back, whatever the
        // record kept from before.
        let form = json!({"kind": "spring", "mate": false, "bore": 0, "travel": 1.5, "spare": 1.0});
        let recorded = json!({"kind": "plain", "shape": "d", "flat": 4.5, "gap": 0.5, "depth": 3});
        for key in form.as_object().unwrap().keys() {
            assert!(held(key, form.clone(), recorded.clone()).is_empty(), "{key}");
        }
    }

    #[test]
    fn a_clause_that_takes_its_controllers_default_drops_its_field_wherever_it_stands() {
        // SolidCraft fills in no defaults: a script that gives `kind` and `a` but leaves the count
        // out has `a` hidden there (a missing count matches no `in`), though the plugin reads the
        // count as 3 and shows `a`. That the condition fails at the defaults (the kind is plain)
        // does not save it.
        let kinds = [opt("plain", "Plain"), opt("stepped", "Stepped")];
        let counts = [opt("2", "2"), opt("3", "3"), opt("4", "4")];
        let stepped = || When::Is("kind", "stepped");
        let e = Entry {
            fields: vec![
                choice("kind", "Kind", "plain", &kinds),
                choice("segments", "Segments", "3", &counts),
                flag("press", "Press-fit ladder", true),
                num("a", "A", 0.0, 0.0, 9.0).when(When::All(vec![stepped(), When::OneOf("segments", &["3", "4"])])),
                num("b", "B", 0.0, 0.0, 9.0).when(When::All(vec![stepped(), When::NoneOf("segments", &["2"])])),
                num("c", "C", 0.0, 0.0, 9.0).when(stepped().and(When::On("press"))),
                num("d", "D", 0.0, 0.0, 9.0).when(stepped().and(When::NotOff("press"))),
                num("e", "E", 0.0, 0.0, 9.0).when(When::Any(vec![When::Is("kind", "plain"), When::Is("segments", "4")])),
                num("f", "F", 0.0, 0.0, 9.0).when(When::All(vec![stepped(), When::OneOf("segments", &["4"])])),
            ],
            ..sample()
        };
        assert_eq!(dropped_when_left_out(&e), ["a", "c", "e"]);
        // Written as none of the other counts, or not off, the plugin and SolidCraft agree.
        let given = json!({"kind": "stepped", "a": 5, "b": 5, "c": 5, "d": 5});
        let p = Params::check(&e, &given).unwrap();
        assert!(p.given("a") && p.given("b") && p.given("c") && p.given("d"));
        assert_eq!(e.field("b").unwrap().schema()["x-solidcraft-visible-when"], json!({"all": [{"field": "kind", "eq": "stepped"}, {"not": {"field": "segments", "in": ["2"]}}]}));
    }

    #[test]
    fn solidcraft_hands_over_only_the_fields_whose_conditions_hold_with_no_defaults_filled_in() {
        let kinds = [opt("plain", "Plain"), opt("spring", "Spring")];
        let shapes = [opt("round", "Round"), opt("hex", "Hexagon")];
        let e = Entry {
            fields: vec![
                choice("kind", "Kind", "plain", &kinds),
                num("bore", "Bore", 0.0, 0.0, 9.0),
                choice("shape", "Shape", "round", &shapes).when(When::NonZero("bore")),
                num("a", "A", 1.0, 0.0, 9.0).when(When::Is("kind", "plain")),
                num("b", "B", 1.0, 0.0, 9.0).when(When::NoneOf("kind", &["spring"])),
                // On a field that may itself be dropped.
                num("c", "C", 1.0, 0.0, 9.0).when(When::NoneOf("shape", &["hex"])),
                picks("faces", "Faces", &["face"], 2).optional().when(When::Is("kind", "spring")),
            ],
            ..sample()
        };
        // The kind left out: an `eq` on it fails, a `not in` holds.
        assert_eq!(as_sent(&e, &json!({"a": 2, "b": 2})), json!({"b": 2}));
        assert_eq!(as_sent(&e, &json!({"kind": "plain", "a": 2, "b": 2})), json!({"kind": "plain", "a": 2, "b": 2}));
        // A bore of 0 hides the shape, and the shape dropped is missing to what it controls.
        assert_eq!(as_sent(&e, &json!({"bore": 0, "shape": "hex", "c": 2})), json!({"bore": 0, "c": 2}));
        assert_eq!(as_sent(&e, &json!({"bore": 3, "shape": "hex", "c": 2})), json!({"bore": 3, "shape": "hex"}));
        // A pick is dropped as any field is.
        assert_eq!(as_sent(&e, &json!({"faces": [{"type": "face"}]})), json!({}));
        // The plugin reads `a` from a script that leaves the kind out, and `c` from one that gives
        // a hexagon but no bore (the shape hidden to it, so round), where SolidCraft hands the
        // hexagon over and drops `c`: no clause of `c`'s takes its field's default.
        assert_eq!(dropped_when_left_out(&e), ["a", "c"]);
    }

    #[test]
    fn a_condition_no_value_of_its_field_meets_is_found() {
        // SolidCraft checks each value a condition names against its field's schema as it loads
        // the manifest, and refuses the manifest for one the field can't take.
        let shapes = [opt("round", "Round"), opt("hex", "Hexagon")];
        let e = Entry {
            fields: vec![
                choice("shape", "Shape", "round", &shapes),
                num("bore", "Bore", 0.0, 0.0, 9.0),
                above("width", "Width", 5.0, 0.0, 9.0),
                num("depth", "Depth", 2.0, 0.5, 9.0),
                int("teeth", "Teeth", 20, 6, 150),
                int("holes", "Holes", 0, 0, 12),
                above("lean", "Lean", 0.0, -5.0, 5.0),
                flag("mate", "Mate", true),
                pick("gear", "Gear", &["body"]),
                num("a", "A", 1.0, 0.0, 9.0).when(When::Is("shape", "square")),
                num("b", "B", 1.0, 0.0, 9.0).when(When::NonZero("width")),
                num("c", "C", 1.0, 0.0, 9.0).when(When::NonZero("depth").or(When::NonZero("teeth"))),
                num("d", "D", 1.0, 0.0, 9.0).when(When::All(vec![When::NoneOf("shape", &["hex", "star"]), When::On("shape")])),
                num("e", "E", 1.0, 0.0, 9.0).when(When::Is("mate", "on")),
                num("f", "F", 1.0, 0.0, 9.0).when(When::NonZero("gear")),
                num("g", "G", 1.0, 0.0, 9.0).when(When::NotOff("lid")),
                // What SolidCraft takes: a size that may be 0, a whole number from 0, a number
                // above a negative least, the options there are, a flag.
                num("h", "H", 1.0, 0.0, 9.0).when(When::NonZero("bore").and(When::NonZero("holes")).and(When::NonZero("lean")).and(When::OneOf("shape", &["round", "hex"])).and(When::NotOff("mate"))),
            ],
            ..sample()
        };
        let found = impossible_conditions(&e);
        let of = |key: &str| found.iter().filter(|f| f.starts_with(&format!("sample.{key}: "))).count();
        assert_eq!(["a", "b", "c", "d", "e", "f", "g", "h"].map(of), [1, 1, 2, 2, 1, 1, 1, 0], "{found:#?}");
        assert_eq!(found[0], "sample.a: its condition names `shape` as \"square\", which is none of its options (round, hex)");
        assert_eq!(found[1], "sample.b: it shows when `width` is not 0, but `width` is more than 0, so it is never 0");
        assert!(found.iter().any(|f| f == "sample.c: it shows when `teeth` is not 0, but `teeth` is at least 6, so it is never 0"), "{found:#?}");
        assert!(found.iter().any(|f| f == "sample.d: it shows when `shape` is on or off, but `shape` is not a flag"), "{found:#?}");
        assert!(impossible_conditions(&sample()).is_empty());
        // A text takes any value up to its length, and no number or flag.
        let label = Entry {
            fields: vec![
                text("label", "Label", "Omi", 8),
                num("depth", "Depth", 1.0, 0.0, 9.0).when(When::Is("label", "Omi").or(When::NoneOf("label", &["a label too long"]))),
                num("size", "Size", 1.0, 0.0, 9.0).when(When::NonZero("label").or(When::On("label"))),
            ],
            ..sample()
        };
        let found = impossible_conditions(&label);
        assert_eq!(found.len(), 3, "{found:#?}");
        assert!(found[0].starts_with("sample.depth: its condition names `label` as \"a label too long\", longer than the 8 characters"), "{found:#?}");
    }

    #[test]
    fn a_field_shows_when_any_of_its_conditions_holds() {
        let mut e = sample();
        e.fields.push(num("depth", "Depth (mm)", 1.0, 0.0, 9.0).when(When::NonZero("bore").or(When::Is("bore_shape", "hex"))));
        let f = e.field("depth").unwrap();
        assert_eq!(f.schema()["x-solidcraft-visible-when"], json!({"any": [{"not": {"field": "bore", "eq": 0}}, {"field": "bore_shape", "eq": "hex"}]}));
        // Shown with a bore; hidden without one, since the bore's shape then is its default.
        assert_eq!(Params::check(&e, &json!({"bore": 5, "depth": 3})).unwrap().num("depth"), 3.0);
        assert_eq!(Params::check(&e, &json!({"depth": 3})).unwrap().num("depth"), 1.0);
        assert!(Params::check(&e, &json!({"bore": 5, "depth": 30})).is_err());
    }

    #[test]
    fn fields_explain_themselves_with_help_links_and_options_with_tips_and_pictures() {
        const SHAPES: [Opt; 3] = [
            opt("round", "Round").tip("A plain hole").image("pictures/bore-round.png"),
            opt("hex", "Hexagon").icon("icons/hex.svg").image("pictures/bore-hex.png"),
            opt("square", "Square"),
        ];
        let f = choice("bore_shape", "Bore shape", "round", &SHAPES).help("The shaft's section").link("https://example.com/forms#bores");
        assert_eq!(
            f.base(),
            json!({"type": "string", "title": "Bore shape", "default": "round",
                   "description": "The shaft's section", "x-solidcraft-help": "https://example.com/forms#bores",
                   "oneOf": [
                       {"const": "round", "title": "Round", "description": "A plain hole", "x-solidcraft-image": "pictures/bore-round.png"},
                       {"const": "hex", "title": "Hexagon", "x-solidcraft-icon": "icons/hex.svg", "x-solidcraft-image": "pictures/bore-hex.png"},
                       {"const": "square", "title": "Square"},
                   ]})
        );
        // A number has its help and its link the same way; neither is written when not given.
        let n = num("bore", "Bore (mm)", 0.0, 0.0, FAR).help("The shaft's diameter").link("https://example.com/forms#bores");
        assert_eq!((n.base()["description"].clone(), n.base()["x-solidcraft-help"].clone()), (json!("The shaft's diameter"), json!("https://example.com/forms#bores")));
        let plain = int("teeth", "Teeth", 20, 6, 150).base();
        assert!(plain.get("description").is_none() && plain.get("x-solidcraft-help").is_none(), "{plain}");
        // What explains a field changes how it is drawn, not what it accepts.
        let e = Entry { fields: vec![f, n], ..sample() };
        assert_eq!(Params::check(&e, &json!({"bore": 5, "bore_shape": "hex"})).unwrap().choice("bore_shape"), "hex");
        assert!(Params::check(&e, &json!({"bore": 5, "bore_shape": "star"})).is_err());
    }
}
