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
```

Add the crate to the workspace's `members`. `./build.sh --plugin <id>` builds it, and
`./build.sh --plugin <id> --test` runs its host tests in SolidCraft.

`src/lib.rs` declares:

- `META`: `manifest::Meta` with the id, name, version (`env!("CARGO_PKG_VERSION")`), a one-line
  description, `min_host_version` `"0.51.0"`, `updates` `"omigamedev/<id>"` and the group icons.
- `COMMANDS`: every SolidCraft command the plugin calls, sorted. The manifest lists them and
  SolidCraft refuses any other.
- `plugin_json()`: `manifest::manifest(&META, &entries, &COMMANDS, hooks)`.
- `omicore::command_plugin!(crate::entries::execute)` (or the plugin's Edit dispatcher).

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
  drops the fields it controls: a condition that holds for the controller's default is written as
  `When::NoneOf` the other values, which a missing field passes. `schema::dropped_when_left_out`
  lists the fields a test should find none of.
- **Sizes follow the scale.** A form's defaults are fixed in `plugin.json`, so a size that
  depends on the model's scale defaults to 0, "from the scale", and its title says so: "Diameter
  (mm, 0 = from the scale)". The command reads `omicore::settings::read` once and turns the
  1/10 reference size into this scale's with `Scale::size(reference, minimum, step)`. A size the
  user types is used as it is. Fits, clearances, walls, bridges and the overhang limit never
  scale.
- **Fits come from the printer profile** (`Settings::printer`): hole compensation, the fit
  classes, print-in-place gaps. Never hard-code a clearance.
- **Refuse before building:** check every input and every combination first, and return
  `Failure::Input(field, why)` naming the field to change. A run that fails halfway leaves
  SolidCraft to roll it back, but a refusal before the first command is clearer.

**Its parts** are built with `omicore::model::Run`:

- `Run::start(host, stems, plane)`, then `run.part(stem)` for each part: every part is a component
  of its own, drawn about its own origin with its axis along +Z. The parts go into the active
  component. Parts that pick their own edges or faces by points (chamfers, print faces) start
  with `Run::start_in_design` instead: SolidCraft 0.51.2 fails such picks in a component placed
  away from the origin, so the parts go into the design, and the active component is active
  again afterwards.
- `run.sketch(...)` and `run.feature("solid.extrude" | "solid.revolve" | …, args)`.
- `run.place(part, Place)` puts the part's component in the design; `run.again(part, place)` adds
  another placement of the same component (four wheels, a hundred track links).
- Parts that move get joints: `run.turns`, `run.turns_on`, `run.slides`, `run.fixed`, and couplings
  with `run.geared` and `run.racked`.
- `run.finish(&mut reply)` makes the placements and joints and writes them into the reply.

**Printing without supports** is designed in, not checked afterwards:

- Use `omicore::kit` for holes whose axis lies flat (teardrops), holes over a void (the hanging
  hole), hexes lying down (a flat on top), and blind holes facing the bed (a 90° cone).
- Use `omicore::hardware` for every screw, insert, nut and bearing: its holes, pockets, bosses
  and counterbores, with the printer's hole compensation.
- Chamfer edges that face the bed; fillet only upward and vertical edges.
- Mark each part's print face with `run.print_face(point)` (`body.print_face`), so a 3MF or STL
  export lies flat. The fake host keeps the faces marked (`print_faces`).
- A form's live preview is thrown away: `run.preview()` (`plugin.preview`) lets a part leave out
  detail the preview does not show.

**Its reply** is JSON: the components made, the numbers that matter for the mechanism (ratio,
travel, angles, clearances), the hardware to buy for bought-part options, and print notes
(material, orientation, walls).

## Printed first, bought parts as options

Every part prints complete by default: printed pins, snaps, bushings, springs and shafts.
Wherever a bought part could go, the form offers it, and the part takes its seat or adaptor:
screws and inserts, steel pins and shafts, bearings, springs, pivot balls.

## Tests

- **Unit tests** for the geometry: pure functions, checked against hand-computed values.
- **Commands against the fake host** (`omicore::fake`, a dev-dependency with the `fake` feature):
  each command's commands, components and joints, every input changed one at a time, and every
  refusal. The fake checks every command against the plugin's own list: declare a marker type
  with `impl fake::Plugin for Mine { const COMMANDS: &'static [&'static str] = &COMMANDS; }` and
  use `type Fake = omicore::fake::Fake<Mine>`. A command the fake doesn't know yet is added to it
  in omicore.
- **Host tests** in SolidCraft: `plugin-tests/*.json` cases, written by the plugin's
  `tools/make_plugin_tests.py` with `tools/plugin_tests.py`, each giving the bodies and volumes
  to expect. `./build.sh --plugin <id> --test` fails on a case that fails and on an entry no case
  covers.
- The manifest stays under 64 KiB and 32 entries (a unit test checks both).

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

- `core/` pinned to the omicore commit the release is built from.
- `solidcraft-workshop.json`: summary at most 160 characters, `description` at most 200, at most
  10 tags, the package as the release's zip, the pictures by path at the release's tag.
- `workshop-description.md`: the listing's description, pasted into the listing's Edit ›
  Description on the Workshop.
- `README.md` for GitHub, `release-notes/<version>.md`, and `images/`.
- Versions follow SolidCraft: 0.51.z for SolidCraft 0.51.
