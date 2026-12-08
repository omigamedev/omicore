# Writing an Omi plugin

Every Omi plugin is a crate under `plugins/<id>/` that compiles `omicore` in. This guide is the
checklist each one follows, so the plugins look and behave alike. OmiGears (`plugins/omigears`) is
the worked example throughout.

## The crate

```
plugins/<id>/
  Cargo.toml          name = "<id>", version 0.51.z, crate-type cdylib + rlib
  src/lib.rs          META, COMMANDS, plugin_json(), omicore::command_plugin!(...)
  src/entries/        one module per group of commands: their forms and how they build
  src/tests.rs        the commands against omicore's fake host
  examples/manifest.rs  prints plugin.json: the example `<id>-manifest` (build.sh runs it)
  icons/              one SVG per entry, in SolidCraft's icon subset
  pictures/           PNG pictures of choices' options
  plugin-tests/       host-test cases (tools/plugin_tests.py writes them)
  shots.json          the pictures for the Workshop and the README (tools/shots.py)
  tools/              the scripts that draw icons and pictures and write the cases
  publish/            drafts of the plugin repository's listing, README and release notes
```

Add the crate to the workspace's `members`. `./build.sh --plugin <id>` builds it, and
`./build.sh --plugin <id> --test` runs its host tests in SolidCraft.

`src/lib.rs` declares:

- `META`: `manifest::Meta` with the id, name, version (`env!("CARGO_PKG_VERSION")`), a one-line
  description, `min_host_version` `"0.51.0"`, `updates` `"omigamedev/<id>"` and the group icons.
- `COMMANDS`: every SolidCraft command the plugin's entries call, sorted. The manifest lists them
  (with Edit's, see below) and SolidCraft refuses any other.
- `EDIT`: which entries Edit part changes ([Edit part](#edit-part)).
- `plugin_json()`: `EDIT.manifest(&COMMANDS, hooks)` (without Edit,
  `manifest::manifest(&META, &entries, &COMMANDS, hooks)`).
- `omicore::command_plugin!(edit = crate::EDIT)`, or with a dialog hook
  `omicore::command_plugin!(edit = crate::EDIT, hook = crate::entries::update_fields)` (without
  Edit, `omicore::command_plugin!(crate::entries::execute)`).

An **exporter** (File › Export, capability `formats@0.2`; OmiLaser Export is the example) is a
plugin of its own, since SolidCraft allows one kind of entry per plugin. Its slots are
`manifest::Slot`s, each a form (`schema::Entry`, its `title` the label File › Export shows) and the
extensions it writes; `plugin_json()` is `manifest::exporter(&META, &slots, &COMMANDS)`, and the
component `omicore::exporter_plugin!(crate::export::export)`, a function of the host, the slot and
its options that returns the file's bytes. `COMMANDS` may hold only commands that read the design
and reach no file; an exporter opens no form, and SolidCraft keeps its log lines to its log, so
what the user must read goes in the file it writes. A design it has nothing to write for is
refused with `Failure::Unsupported`, which SolidCraft shows with the plugin's name. Its host-test
cases export a design and expect the file's size in bytes.

## A command

**Its form** is an `omicore::schema::Entry`: name, title, ribbon label, group, icon, whether it
runs as a job, and its fields, built with `num`, `above`, `int`, `choice`, `flag` and `pick`.

- **Every field has a tooltip:** `.help("…")` says what the value does, in which unit, and what a
  typical value is. Write it for someone who has never seen the part.
- **Choices are shown, not only named:** an option whose shape matters gets a picture,
  `opt(...).image("pictures/<name>.png")` (PNG, at most 512 KiB, about 512 × 384, drawn by the
  plugin's `tools/make_pictures.py` so it can be redrawn), and a tooltip, `.tip("…")`.
- **Longer explanations link to the README:** `.link("https://github.com/omigamedev/<id>#<anchor>")`.
- Group fields under headings with `.section("…")`; show a field only when it applies with
  `.when(When::…)`. SolidCraft reads a controlling field that a script leaves out as missing, and
  drops the fields it controls when their condition fails: a missing field matches neither `Is`,
  `OneOf` nor `On`, and SolidCraft fills in no defaults first. A clause that holds for its
  controller's default is written so that a missing field passes it too, wherever it stands (in
  an `All` that fails at the defaults as well): `When::NoneOf` the other values for a choice,
  `When::NotOff` for a flag that defaults to on (a mate's bore, `NotOff("mate")`).
  `schema::dropped_when_left_out` checks clause by clause, and plays every script that gives a
  field with its condition's fields left out or set (`schema::as_sent` hands it over as
  SolidCraft does): it lists every field the plugin would read from a script that SolidCraft
  drops, and each plugin's tests find none in its entries.
- **Sizes follow the scale.** A form's defaults are fixed in `plugin.json`, so a size that
  depends on the model's scale defaults to 0, "from the scale", and its title says so: "Diameter
  (mm, 0 = from the scale)". The command reads `omicore::settings::read` once and turns the
  1/10 reference size into this scale's with `Scale::size(reference, minimum, step)`. A size the
  user types is used as it is. Fits, clearances, walls, bridges and the overhang limit never
  scale.
- **Fits come from the printer profile** (`Settings::printer`): hole compensation, the fit
  classes, print-in-place gaps. Never hard-code a clearance. Every printed fit is the hole
  compensation plus a fit class (the plan, section 4.4), never the hole compensation alone: press
  for bearings and dowels, snug for a bore on its shaft, hex pockets and bosses, sliding for a part
  that turns on a pin or slides, loose for clearance only. A slicer that compensates holes
  (`print_hole_comp` 0) then still leaves each fit its room. Read the profile only when the part
  is printed (`Fit::printed`): one `parameters.list`, and `Fit::of(params, module, &printer)`
  gives a bore its `clearance` (snug, 0.35 mm in a design without the parameters), a hole a part
  turns on its `running` (sliding, 0.55) and a bearing's seat its `seat` (press, 0.15).
- **Refuse before building:** check every input and every combination first, and return
  `Failure::Input(field, why)` naming the field to change. A run that fails halfway leaves
  SolidCraft to roll it back, but a refusal before the first command that changes the design is
  clearer. Only reads come first: `plugin.preview` and the settings.
- **Previews are light:** a command entry is previewed as the form changes, and its result is
  thrown away; only the plugin's own computing counts against its 30 s. `run.preview()` asks
  `plugin.preview` once a run and keeps the answer; a plugin that reads it before the run, to
  check its inputs, hands it in with `Run::start(…)?.previewing(preview)`, and nothing asks
  again. In a preview, build what is slow more lightly (fewer points per flank, a piece left
  unjoined beside the body with `run.beside`), in the same kinds of steps as the run that is
  kept, so an edit's preview plans as its Apply does. Declare an entry `job` only when its own
  computing takes long.

**Its parts** are built with `omicore::model::Run`:

- `Run::start(host, stems, plane)`, then `run.part(stem)` for each part: every part is a component
  of its own, drawn about its own origin with its axis along +Z. The parts go into the active
  component, in the placement of it the user activated (`component.list`'s `active_path`), which
  `run.world` works in. Parts that pick their own edges or faces by points (chamfers, print
  faces) start with `Run::start_in_design` instead: SolidCraft 0.51.2 fails such picks in a
  component placed away from the origin, so the parts go into the design, and the active
  component is active again afterwards, in that placement.
- `run.sketch(...)` and `run.feature("solid.extrude" | "solid.revolve" | …, args)`.
- `run.place(part, Place)` puts the part's component in the design; `run.again(part, place)` adds
  another placement of the same component (four wheels, a hundred track links), two host calls
  each with its move. `run.again_by(part, shift)` copies a part already in its place, shifted and
  turned as it is, in one call: a long row of copies, such as a track's straight runs.
- Parts that move get joints: `run.turns` and `run.turns_on` (about the part's own Z),
  `run.slides` and `run.slides_on(part, on, limits)` (along the part's own X, wherever it is
  placed), `run.fixed`, and couplings: `run.geared` between two parts' turning joints,
  `run.racked` between a pinion's turning joint and a rack's sliding one, `run.linked` between
  any two that turn or slide. A joint about another line takes it in the set's frame, where the
  parts are placed (`run.turns_about(part, on, point, axis, limits)`, `run.ball(part, on,
  point)`), or in the part's own frame, going wherever the part is placed
  (`run.turns_about_own(part, on, point, dir)`, `run.slides_along(part, on, point, dir)`, whose
  `JointId` takes `run.limit` and `run.name_joint`). Joints that come back to where they started
  close a loop, which SolidCraft solves as one. Every joint's name is the run's own: one another
  joint has takes its part's number, then `.2`, `.3`.
- `run.finish(&mut reply)` makes the placements and joints and writes them into the reply.

**Printing without supports** is designed in, not checked afterwards:

- Use `omicore::kit` for holes whose axis lies flat (teardrops), holes over a void (the hanging
  hole), hexes lying down (a flat on top), and blind holes facing the bed (a 90° cone).
- Use `omicore::hardware` for every screw, insert, nut and bearing: its holes, pockets, bosses
  and counterbores, with the printer's hole compensation.
- Chamfer edges that face the bed; fillet only upward and vertical edges.
- A part that overhangs whichever way it stands is printed split, each piece laid on its cut,
  with pins to line the pieces up: a printed worm is two halves cut along its axis, and
  `omicore::bore::Bore::lying_outline` draws a bore through the cut so it prints either way up. A
  printed part may take another shape than a machined one where that shape only prints over air
  (`Fit::made_by_printing`): a bevel pinion's back cone at 45° (`omicore::gear::Blank::printable`).
  `tools/print_audit.py` checks every OmiGears part with OmiPrint's print check
  ([what it found](audits/omigears-support-free.md)).
- Mark each part's print face, so a 3MF or STL export (`lay_on_print_faces`) or a slicer lays it
  flat: `run.print_face(point)?` once the part's body is complete, `point` well inside the flat
  face it prints on, in the part's own frame (`body.print_face` takes it in the design's, which
  `run.world` works out). A preview marks none, so no check is needed around it. The reply lists
  the bodies marked as `print_faces`, and a face SolidCraft refuses as one of its `warnings`; the
  part is made all the same. List `body.print_face` and `plugin.preview` in the manifest's
  commands (or hand the run the preview's answer).
- **SolidCraft 0.51.2 ends the run when `body.print_face` finds no face at its point**, or one
  that is not flat: the command fails, and a plugin's run ends with any command that fails. The
  plugin is handed the error, but every call after it fails too, and the run's result is that
  error, whatever the plugin does with it. So on 0.51.2 `Run::print_face`'s path that turns a
  refusal into a warning, and makes the part all the same, never runs: one point off its face
  fails the whole command, and nothing is made. What keeps that from happening is the point
  itself, checked by the unit tests against what the part drew (below).
- SolidCraft takes the face nearest that point: one over a bed chamfer takes the chamfer's flat
  bevel, and the part exports tilted (`Run::print_face` clears such a mark and warns), one in a
  hole's mouth a curved face it refuses. So the point sits well inside its flat face, at least
  `kit::PRINT_FACE_MARGIN` clear of the chamfers (twice `print_elephant_foot`: they grow with it),
  holes and mouths. Draw the face on the bed (the footprint drawn in by its chamfer, less what is
  cut through the bed) and take `kit::print_point` on it; refuse an input that leaves none. Test
  the point at extreme inputs (thin walls, large bores, a large elephant's foot) against what the
  fake recorded (`Fake::sketch`, `outline::clearance`).
- `run.finish` hides each part's sketches with its Sketches folder: a sketch a sweep, a loft or a
  coil is made from shows until it is hidden (one an extrude or a revolve uses hides itself), and
  SolidCraft 0.51 keeps the folders a plugin run hides, not its sketches hidden one by one. List
  `browser.visibility`. A command that cuts into the user's own component hides no folder there,
  where the user's own sketches are too: it draws only sketches its extrudes and revolves use,
  which hide themselves (OmiPrint's fastener).

**Its reply** is JSON: the components made, the numbers that matter for the mechanism (ratio,
travel, angles, clearances), the hardware to buy for bought-part options, and print notes
(material, orientation, walls).

## Printed first, bought parts as options

Every part prints complete by default: printed pins, snaps, bushings, springs and shafts.
Wherever a bought part could go, the form offers it, and the part takes its seat or adaptor:
screws and inserts, steel pins and shafts, bearings, springs, pivot balls.

## Edit part

Every part stays editable: `omicore::edit` records each run of an editable entry in the design
(its inputs, parts, placements, sketches, features, joints and picked bodies) and gives the plugin
an `edit` entry, **Edit part**, that reopens the form that made a picked part and changes the part
in place. A plugin adopts it in `src/lib.rs`, and nothing in its entries changes:

```rust
/// The entries whose parts Edit part changes.
pub const EDITABLE: [&str; 3] = ["rim", "tire", "hub"];

pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::build);

pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);
```

- `Edit::new(&META, &editable, forms, run)`: the entries to record, the function giving every
  entry's form, and the one running an entry. An entry left out runs as before, unrecorded (a
  check that makes nothing). `.naming(…)` changes the entry's words (OmiGears' *Edit gear*, its
  `gear` pick) and `.older(…)` reads records older than parts; neither is needed.
  `.joints_at_once()` deletes an edited record's joints in one `selection.delete` instead of one
  call each, which the manifest then lists: for parts many joints hold (OmiDrive's rigid groups),
  with `const JOINTS_AT_ONCE: bool = true;` in the fake's marker. OmiDrive sets it, and OmiLaser
  for a laminated gear's layers, each held by a joint. Every plugin's edit redefines a feature
  whose sketch it draws with other curves (a gear's teeth more or fewer, its bore in the same
  sketch) though the feature's own inputs are as they were: left alone, SolidCraft 0.51.2 fails
  it as the history rolls forward ("unknown complete source profile").
- A plugin with a dialog hook names it beside Edit,
  `omicore::command_plugin!(edit = crate::EDIT, hook = crate::entries::update_fields)`.
  SolidCraft fills the inputs a script leaves out of a hooked form with their defaults before the
  entry runs, which an edit would take for inputs given; Edit's hook answers an edit (`op`) with
  each field's recorded value as its default, over the plugin's own hook.
- `EDIT.manifest` lists the entries and then `edit`, in the first editable entry's ribbon group,
  and the commands: the plugin's own `COMMANDS` with Edit's (`omicore::edit::COMMANDS`), sorted.
  Keep `COMMANDS` to what the entries call. The fake checks the same list when the plugin's
  marker says so: `impl fake::Plugin for Mine { …; const EDIT: bool = true; }`.
- Draw `icons/edit.svg` in `tools/make_icons.py`: one of the plugin's parts in the grey roles and
  SolidCraft's edit pencil over it (OmiGears' kit has `pencil`).
- Write a `## Editing a part` section in `publish/README.md`: the pick's "More about this field"
  link opens it (`#editing-a-part`), and the tests that check every link find it. Say what an
  edit keeps for the plugin's kinds of parts.
- Add `EDIT.entry()` to the tests that check every form's help and links, test an edit of each
  entry against the fake (`EDIT.execute(&mut h, entry, &json!({…, "op": "1"}))`), and give the
  host tests a case of each: a design saved after a run (moved, its joints turned) that an edit
  starts from, and an `edit` case that expects `interactive_required` (headless SolidCraft opens no
  form).

What a run must do for its parts to edit well, all of which `Run` does already:

- Build each part with `run.part` and its features with `run.sketch` and `run.feature`, as a new
  run would: an edit runs the entry again, and changes the record's steps in place where the new
  run takes the same kinds of steps in the same order, else builds the part again in its
  component. Keep a preview's steps the kinds the kept run makes.
- Place a part again with `run.again`, or `run.again_by` (one call, a copy of a placement
  shifted). The record keeps a part's other placements by its component, and where `again_by`'s
  went; an edit keeps them, each where the user's placement puts it, and makes the part anew when
  their number changes. OmiWheels' track, which uses it, is left out of the editable ones for its
  host calls.
- Leave out an entry whose run is near its 256 host calls: an edit takes more than a run, about
  ten calls of its own, two for each joint (deleted and made again; one for each with
  `.joints_at_once()`, and one call for them all), and two or three for each sketch it changes in
  place, where a run takes one; a sketch or feature the new inputs leave as it was, but for its
  name, takes none, and a part already where it goes is not moved. Test an edit of the largest
  inputs, one size changed at a time, against the fake (OmiChassis' steering: 140 to 200 calls;
  OmiDrive's axle, its differential's module changed: about 240).
- Name everything from the inputs (`Run` adds the suffix): names follow the inputs on an edit,
  except names the user gave.
- Give points and axes in the design's coordinates through `run.world` and `run.axis`: an edit
  puts a part back at its component's origin while such a feature changes (picks by points, a
  Shaft Spline's face, a sheet metal recognition's face, patterns, revolves, coils and
  primitives: SolidCraft 0.51.2 reads them in the design's coordinates in a placed component
  too); a part whose such features stay as they were stays where it is. A body recognised as
  sheet metal (`sheet.recognize`, `omicore::laser`'s parts) is a feature of its part, changed in
  place as a solid's is.
- Make the joints with `Run`'s calls, or a `joint.rigid_group` after them (OmiDrive's `Held`, one
  call for a case's half, ring and pins): an edit deletes them, makes them again, and turns each as
  far as it was; of a closed loop (a steering's), it turns the first the record turned, and the
  rest of the loop follows it.
- Read the design only with the commands an edit's plan may ask (`omicore::edit`'s `READS`:
  `parameters.list`, `plugin.preview`, `inspect.*`, `model.*`, `body.print_faces`…): the plan
  asks the design itself, so it refuses what the run will. A sketch made only to read with (a
  body projected into it with `sketch.create`, `sketch.project` and `sketch.finish`, read with
  `sketch.inspect` and deleted again: OmiLaser's silhouette of a body) is made and deleted in the
  design by the plan as the run makes and deletes it; the plan deletes one the run leaves.
- An entry that picks bodies takes its picks as `pick` or `picks` fields made `.optional()`, and
  refuses a new run without them: the edit form opens without them (SolidCraft checks a pick
  against the geometry as it is now, which the run changed), and the edit keeps the recorded ones.
- An entry that changes bodies it did not make (cuts the user's body into pieces, renames or hides
  it) is remade on an edit: what it made goes, the bodies are put back, and it runs again. One
  that only adds features to a user's body (holes) is changed in place like a part, and so is one
  that works with a copy of it and leaves the body alone (OmiMold cuts each piece's cavity with a
  copy of the part, `solid.move` with `copy`).

A script edits a part by running its entry with `op`, the record's key, and the inputs it changes:
they are laid over the recorded ones.

- SolidCraft drops a call's input whose condition fails as it reads the call, and a script that
  edits leaves the fields the condition names to the record. So `Edit::written` writes an editable
  entry's conditions lenient (`schema::lenient`): each part a missing field fails (`Is`, `OneOf`,
  `On`) is written as its complement, which a missing field passes, joined with its field's own
  condition, so that the form shows what it showed. The manifest's tests compare each field with
  `EDIT.written()`, not with the entries as declared.
- An input that the recorded inputs would leave unread (a module for a gear sized by a pitch) is
  refused before anything changes, naming the fields to give with it (`schema::held_back`). A
  form's call gives every field that shows, so only a script's can be refused.
- An entry with a dialog hook is written as declared: SolidCraft gives each field a script leaves
  out its default before it reads the conditions, so a script that edits through it gives the
  fields that control its inputs too (OmiPrint's test pieces: `"mode": "pieces"`).
- SolidCraft 0.54 does the same for every entry, hook or not: a controller a script leaves out
  takes its default before the conditions are read, and an input that default hides is dropped
  before the plugin sees it, so the lenient conditions only help before 0.54 (SolidCraft e72752073a). A scripted edit (and a
  host case) gives the choice that shows each input it changes; the READMEs say so.
- A record keeps its format (`v`). When what an entry makes of its inputs changes, bump
  `omicore::edit`'s `FORMAT` and spell the older records' inputs out in `.older(...)`, which may
  say what it kept in the edit's reply: OmiGears keeps 0.50.3's printed fits as a Custom fit. The
  format is every plugin's, so `.older` names the formats it changes by number (`format < 3`),
  never "older than now".
- `omicore::fake::passed(&plugin_json(), entry, &params)` gives what SolidCraft hands an entry
  without a hook for a script's call: test scripted edits through it.

## Laser parts and their role names

A part cut from sheet (OmiLaser's, and any plugin's laser-cut panels) is built with
`omicore::laser`, so that OmiLaser Export, which can't read a plugin's own data, finds it by its
names (plan R3.4).

**The part.** A component of its own, named `<part>`, holding one sheet body named `<part>`
(`sheet.recognize`, with the rule `OmiLaser <t> mm`, its top face the sheet's surface), as thick
as the laser profile's sheet. It is drawn flat about the component's own origin: its bottom face
at z = 0, its top face, which faces the laser, at z = sheet. A part that the laser cuts into
pieces (the kerf comb's strips) has one body for each piece, `<part>`, `<part> (1)`… A part can be
placed more than once, laid flat and in its assembled box: its sketches belong to its component
once, so read each component once, in its own frame.

**Its role sketches,** in that component, every one parallel to its XY with sketch x and y the
part's own X and Y, in mm:

| Sketch | Holds | On the plane | Layer (`laser_layer_*`, default) |
|---|---|---|---|
| `<part> laser cut` | the closed contours cut through: the outline and its holes. The body is this sketch extruded by the sheet | z = 0 | cut, C02 |
| `<part> laser cut lines` | single cut strokes, open or closed, that take away only the kerf: lines between pieces cut from one part, a living hinge's slits. Never offset for kerf | z = 0 | cut, C02, with no kerf offset |
| `<part> laser score` | lines marked, not cut: labels in OmiLaser's single-stroke font, scales, fold and centre lines. Cut into the body 0.1 mm deep, a kerf wide | z = sheet | score, C01 |
| `<part> laser engrave` | closed regions filled (raster): cut into the body 0.2 mm deep | z = sheet | engrave, C00 |
| `<part> laser note` | guides never sent to the laser: registration marks, notes. Reserved for `layout` and `engrave-jig` | z = sheet | note, T1 |

A role may carry qualifiers after it, in this order, each one space apart:

- `as drawn`: its closed contours are cut as drawn, with no kerf offset on any layer: the kerf
  comb measures the kerf, so it must not be compensated (`Kerf comb laser cut as drawn`).
- `<power>% <speed> mm/s`, and ` <n> passes` when more than one: the sketch's own settings, in
  place of the profile's for its role: the engraving grid's cells
  (`Engrave grid laser engrave 40% 30 mm/s`). Numbers are plain decimals (`7.5`), power in % and
  speed in mm/s, as LightBurn keeps them in its files.

Every curve is a line, an arc, a circle or a spline (`sketch.inspect` reads them exactly), and no
sketch holds construction curves. Parse a name from its end: the passes, the settings, `as drawn`,
then the role (`laser cut lines` before `laser cut`); what is left is `<part>`. `omicore::laser`
writes and parses these names (`role_name`, `parse_role_name`). A part's other sketches are not
roles and are left out: SolidCraft 0.51.2 refuses a thin cut from a sketch with no closed profile
once any body of the design is sheet metal, so a `cut lines` or `score` sketch of open strokes
alone is cut into the model from a copy beside it, `<part> cut lines sketch` or
`<part> scoring sketch`, which also holds a 1 mm square the cut leaves out.

**Layouts and artwork.** OmiLaser's `layout` makes a component for each sheet, `Layout sheet <k>`,
with no body: its `Layout sheet <k> laser note` sketch holds the sheet's outline, its margin and
its label, and inside it is a placement of each part laid on that sheet (a copy of the part's
component, its transform the part's place on the sheet, flat). The parts' role sketches are their
components' own, so a sheet is written by its placements, each part's roles where its placement
puts them. OmiLaser Export writes a design that has such sheets from them, sheet by sheet, and
leaves out the parts' other placements (where they were made), so nothing is cut twice. An
`engrave-jig` makes, beside its jig plate, `<jig> artwork`: a component with no body whose
`laser score` and `laser note` sketches lie at the engraved parts' height in the jig's own frame.
It is engraved on the parts the jig holds, not cut from sheet, and its placement is the jig's. A
run's suffix goes after both names (`Engrave jig 2x3 (2)` and `Engrave jig 2x3 artwork (2)`), as
after `Layout sheet <k>`. OmiLaser Export finds them by these names: it scores the artwork on a
layer of its own (C06, its output off) over the jig, wherever the jig goes.

**Kerf.** The profile's `laser_kerf_in` says where the kerf is made up, never twice. `geometry`:
every `laser cut` contour is already the laser's path (outlines out, holes in by half the kerf),
so every layer's kerf offset is 0. `layer`: the contours are as drawn, and the cut layer takes
LightBurn's kerf offset of half `laser_kerf`, except `cut lines` and `as drawn` sketches, which
go on a cut layer of their own with none.

**The profile** is the design's `laser_*` parameters (`omicore::laser::read`): `laser_machine`,
`laser_watts`, `laser_kerf`, `laser_kerf_in`, `laser_material`, `laser_sheet`, the power (%),
speed (mm/s) and passes of each role (`laser_cut_power`, `laser_cut_speed`, `laser_cut_passes`,
and the same for `score` and `engrave`), `laser_engrave_interval`, and the four
`laser_layer_cut`, `laser_layer_score`, `laser_layer_engrave`, `laser_layer_note`.

Where this differs from R3.4: R3.4's roles are cut, score, fill engrave, cut text and notes. A
sketch's closed contours would all take LightBurn's kerf offset, so single strokes need a role of
their own (`cut lines`); and OmiLaser cuts no text through the sheet, so cut text stays a role of
SolidCraft's own flat-pattern DXF profile only. In that DXF (`sheet.export_dxf`), score lines and
engraved regions are both pockets, 0.1 and 0.2 mm deep: LightBurn fills both, and OmiLaser
Export keeps them apart.

## Tests

- **Unit tests** for the geometry: pure functions, checked against hand-computed values.
- **Commands against the fake host** (`omicore::fake`, a dev-dependency with the `fake` feature):
  each command's commands, components and joints, every input changed one at a time, and every
  refusal. The fake checks every command against the plugin's own list: declare a marker type
  with `impl fake::Plugin for Mine { const COMMANDS: &'static [&'static str] = &COMMANDS; }` and
  use `type Fake = omicore::fake::Fake<Mine>`. Give it a printer profile with `set_param`, and
  set `preview` for a form's preview; `print_faces` holds the marks (each body, its face and the
  point that marked it), and `sketch(name)` reads back what a sketch drew. A command the fake
  doesn't know yet is added to it in omicore. An ordinary entry has 256 host calls: test the
  largest inputs. SolidCraft 0.51.2 counts each progress report (`run.progress`, and the one
  `run.finish` makes) as a host call too, which the fake does not record; asking whether the run
  was cancelled is free.
- **Host tests** in SolidCraft: `plugin-tests/*.json` cases, written by the plugin's
  `tools/make_plugin_tests.py` with `tools/plugin_tests.py`, each giving the bodies and volumes
  to expect, and the reply's `print_faces` (`write(…, faces=…)` names the parts each case lays on
  one), so a print face SolidCraft refuses fails the case. `./build.sh --plugin <id> --test`
  fails on a case that fails and on an entry no case covers.
- **Fleet print audit**, `tools/fleet_audit.py`: the support-free audit of `tools/print_audit.py`
  for any plugins, not OmiGears alone. It runs each plugin's host cases (`plugin-tests/*.json`
  that build a part) headless, then OmiPrint's print check on every printed body standing on its
  marked print face. Build the audited plugins and OmiPrint first (`./build.sh --plugin <id>`),
  set `SOLIDCRAFT_CLI`, and run `py -3.11 tools/fleet_audit.py omipower omidrive --jobs 4 --json
  fleet.json` (`--only GLOB` picks cases). It prints each case and the summary after it:
  per plugin the cases clean, with errors, failed to run and with bodies the print check did not
  check, each distinct error with its worst value, the cases whose reply marked no print faces,
  the `neck` warnings per body kind, and the heaviest bodies. Cases that start from a design run
  in a copy of it. `--summary fleet.json` prints the summary of an earlier run. It exits 1 when a
  case failed to run or a body was not checked, not on print-check errors (those need an accepted
  list first). It installs into a scratch plugins folder, never SolidCraft's.
- The manifest stays under 64 KiB and 32 entries (a unit test checks both).
- There is no CI on GitHub: everything runs on a machine with SolidCraft, which GitHub's runners
  don't have, as does `host-check`, which builds against a SolidCraft checkout.
- **`tools/test_all.sh [<id> ...]`** runs every test: `cargo test`, then `./build.sh --plugin
  <id> --test` for each plugin (every one by default), with `SOLIDCRAFT_CLI` or the
  `solidcraft-cli` on the `PATH`, and prints one table of each crate's unit tests and each
  plugin's host cases, with what failed after it; each step's log stays in
  `target/omi/test-all/`, and it exits 1 when anything failed. Run it before merging into main,
  and every night on the machine with SolidCraft, in a clone of its own kept on main: against the
  SolidCraft installed, and against SolidCraft's main, a `(nightly)` pre-release of
  [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft/releases) (unzip its
  `windows-x64-portable.zip` and set `SOLIDCRAFT_CLI` to the `solidcraft-cli.exe` in it). From
  cron:

  ```
  0 3 * * * cd ~/omi-nightly && mkdir -p target/omi && { git pull --ff-only && tools/test_all.sh; } > target/omi/nightly.log 2>&1
  ```

  or, on Windows, a task in Task Scheduler, made in PowerShell:

  ```powershell
  $run = New-ScheduledTaskAction -Execute "C:\Program Files\Git\bin\bash.exe" `
      -Argument '-lc "cd /d/omi-nightly && mkdir -p target/omi && { git pull --ff-only && tools/test_all.sh; } > target/omi/nightly.log 2>&1"'
  Register-ScheduledTask -TaskName "Omi nightly tests" -Action $run -Trigger (New-ScheduledTaskTrigger -Daily -At 3am)
  ```

  `target/omi/nightly.log` ends with the table.

## Pictures

- `shots.json` describes the plugin's pictures: entries with their params, colours, camera and
  size. `python tools/shots.py <id>` builds each scene with SolidCraft headless (`run
  --plugins-dir <scratch>`, then `snapshot` or `render`) and writes `target/omi/<id>/images/`.
  Never install into the real plugins folder, and never use the MCP tools on a design.
- The Workshop shows PNG, JPEG or WebP, at most 10 MiB each and 20 a version; the first is the
  cover, shown 4:3. Pictures must show real output of the plugin.
- Icons are SVG in SolidCraft's icon subset: `viewBox="0 0 64 64"`, absolute paths, circles and
  groups, the palette's role colours or `currentColor`, no text.

## Publishing, in the plugin's own repository

The drafts of a plugin's files are in its `publish/` here, and `tools/shots.py` makes its
`images/`; at a release they go to the plugin's repository, which has:

- `core/` pinned to the omicore commit the release is built from.
- `solidcraft-workshop.json`: summary at most 160 characters, `description` at most 200, at most
  10 tags and 20 images with the cover first, the package as the release's zip, the pictures by
  path at the release's tag.
- `workshop-description.md`: the listing's description, pasted into the listing's Edit ›
  Description on the Workshop.
- `README.md` for GitHub, `release-notes/<version>.md`, and `images/`.
- `release.sh`, copied from omicore's `templates/plugin-repo/`.
- Versions follow SolidCraft: 0.51.z for SolidCraft 0.51.

`python tools/check_publish.py [<id> ...]` checks the drafts of every plugin that has a
`publish/`; run it before merging into main:

- the Workshop's limits, and the cover first: the first image is the first still of
  `shots.json`, 4:3;
- the pictures: the listing's are stills `tools/shots.py` makes, the description's are among the
  listing's (the Workshop finds them by file name there), the README's are shots';
- every "More about this field" link (`x-solidcraft-help`) names a section of the README, as
  GitHub makes its anchors;
- the release notes for the crate's version are there;
- the listing's id, name, version, `min_app_version` and package are the crate's.

It prints each plugin's checks and exits 1 on any problem. In a plugin's repository,
`python3 core/tools/check_publish.py --listing .` checks its own files against the crate in
`core/`, and the pictures in `images/` themselves (there, at most 10 MiB, of their type).

A release is made with the GitHub CLI (`gh`, signed in) from a machine with SolidCraft, by the
plugin repository's `release.sh` (copied from `templates/plugin-repo/release.sh`). It reads the
id, name and version from `solidcraft-workshop.json`, checks the tree is clean and on main with
`release-notes/<version>.md`, builds `<id>-<version>.zip` through `core/build.sh --test` (so the
host tests run in SolidCraft), checks the listing (`core/tools/check_publish.py --listing .`), then
tags `v<version>`, pushes main and the tag, and makes the GitHub release ("<name> <version>", with
the release notes and the zip), or attaches the zip to the release when one is already there. A
zip already attached is never replaced. `./release.sh --dry-run` stops before tagging. The steps:

1. In omicore, set the plugin's version (its `Cargo.toml`) and its drafts in `publish/`, and
   merge. Make its pictures with `tools/shots.py` (`target/omi/<id>/images/`).
2. In the plugin's repository, on a branch, move `core/` to that commit (`git -C core fetch &&
   git -C core checkout <commit>`), copy in the drafts (`cp -r core/plugins/<id>/publish/. .`)
   and put the pictures in `images/`.
3. Run `./release.sh --dry-run`, then merge into main and run `./release.sh` there: main's
   listing names the tag, which holds its pictures, and the release holds the zip.
4. Refresh the listing on the Workshop from GitHub: it reads `solidcraft-workshop.json` from main,
   the pictures at the tag and the package from the release.
