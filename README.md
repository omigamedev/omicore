# omicore: the shared code of the Omi plugins

The Omi plugins make parts for [SolidCraft](https://github.com/tangency-labs/solidcraft) that build
into 3D-printable vehicles and machines: gears, shafts and joints, differentials, wheels and
tracks, suspension and steering, battery holders, and the tools to print, mold and laser-cut
them. They are building blocks, not kits: every part is an ordinary editable component, sized by
one scale and fitted to your printer.

Each plugin has its own repository, release and Workshop listing, and each is built from the code
in this repository, which it holds as a git submodule (`core/`).

| Plugin | Repository | Commands | Status |
|---|---|---|---|
| OmiGears | [omigears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives | 0.50.3 released; 0.51.0 built (unreleased) |
| OmiPrint | [omiprint](https://github.com/omigamedev/omiprint) | `printer`, `print-check`, `fastener`, `split` | built (0.51.0, unreleased) |
| OmiWheels | [omiwheels](https://github.com/omigamedev/omiwheels) | `rim`, `tire`, `hub`, `track` | all four built (0.51.0, unreleased) |
| OmiDrive | [omidrive](https://github.com/omigamedev/omidrive) | `shaft`, `ujoint`, `coupling`, `bearing`, `adaptor`, `differential`, `gearbox`, `axle` | `shaft`, `ujoint`, `coupling`, `bearing` and `adaptor` built (0.51.0, unreleased); `differential`, `gearbox` and `axle` planned |
| OmiChassis | [omichassis](https://github.com/omigamedev/omichassis) | `balljoint`, `arm`, `knuckle`, `shock`, `steering`, `block`, `bracket` | planned |
| OmiPower | [omipower](https://github.com/omigamedev/omipower) | `battery`, `motor-mount`, `servo-mount`, `tray` | planned |
| OmiMold | [omimold](https://github.com/omigamedev/omimold) | `mold`, `mold-box`, `ring-mold`, `mold-check` | built (0.51.0, unreleased) |
| OmiLaser | [omilaser](https://github.com/omigamedev/omilaser) | `laser`, `plate`, `box`, `gear-plate`, `engrave-jig`, `layout` | built (0.51.0, unreleased) |
| OmiLaser Export | [omilaser-export](https://github.com/omigamedev/omilaser-export) | an exporter: LightBurn projects (`.lbrn2`) and laser SVGs | built (0.51.0, unreleased) |

**Why several plugins.** A SolidCraft plugin holds at most 32 commands and a 64 KiB manifest, and
SolidCraft has no dependencies between plugins. It also allows one kind of entry per plugin, so
OmiLaser's exporter is a plugin of its own. Each plugin carries all the code it uses,
compiled in from here, and parts that build each other live in one plugin. The plugins share
numbers through the design: the scale (`omi_scale`) and the printer profile (`print_*`) are design
parameters that every plugin reads.

## Plan and progress

- [docs/vehicle-parts-plan.md](docs/vehicle-parts-plan.md): what each plugin will make, the rules
  every part follows (scale, fits, printing without supports) and the order of work.
- [docs/visual-plan.html](https://htmlpreview.github.io/?https://github.com/omigamedev/omicore/blob/main/docs/visual-plan.html):
  the same plan drawn, with every part's variations and parameters and a scale selector.
- [docs/research/](docs/research/): the research behind it, from hobby RC projects to vehicle
  engineering, with its sources.
- Work is tracked in this repository's [issues](https://github.com/omigamedev/omicore/issues),
  labelled by plugin, and its [milestones](https://github.com/omigamedev/omicore/milestones), one
  per phase. Open issues here, whichever plugin they concern. The issues of every repository are on
  the [Omi plugins](https://github.com/users/omigamedev/projects/1) project board.

## The source

A Cargo workspace: the shared code in one crate, and a crate for each plugin.

```
crates/omicore/   the shared code every plugin compiles in
plugins/<id>/     a plugin: its commands, its forms, icons, pictures, host tests and tools
tools/            the licence list every package carries, the writer of every plugin's host tests, the
                  plugins' Workshop pictures (shots.py), the check of their publishing drafts
                  (check_publish.py), every test of every plugin at once (test_all.sh) and
                  OmiGears' support-free audit (print_audit.py)
templates/        a plugin repository's release.sh: tests, tags and publishes a release with gh
wit/              SolidCraft's plugin interface
build.sh          ./build.sh [--plugin <id>] [--out <dir>] [--test]
```

There is no CI on GitHub: the tests run on a machine with SolidCraft. `tools/test_all.sh` runs
every test of every plugin and prints one table of the results, and `tools/check_publish.py`
checks the publishing drafts ([the plugin guide](docs/plugin-guide.md#tests)).

| Where | What is in it |
|---|---|
| `crates/omicore/src/gear.rs`, `tooth.rs`, `mech.rs` | The geometry: involute, bevel, worm and cycloidal gears; ratchets, Geneva drives, sprockets and pulleys. No SolidCraft in them |
| `crates/omicore/src/outline.rs`, `sketch.rs` | Outlines as lines, curves, arcs and circles, and the sketch SolidCraft takes in one command |
| `crates/omicore/src/schema.rs`, `manifest.rs` | The forms' fields (their help, "More about this field" links, and their options' tips and pictures), and a plugin's `plugin.json` written from them |
| `crates/omicore/src/bore.rs` | Fits, bores and hubs |
| `crates/omicore/src/shaft.rs` | Shafts' sections as they print lying on a flat, the bores that take them lying down, standard shafts, E-clips and torsion |
| `crates/omicore/src/model.rs` | A run: components, placements, joints and couplings, and each part's print face |
| `crates/omicore/src/mesh.rs` | A body's triangle mesh as `model.mesh` gives it, read at the finest chord SolidCraft will hand over, chosen before asking from how detailed `inspect.measure` says the body is: areas, volumes (below a plane too), the faces facing a way, high points, regions, rays and thicknesses |
| `crates/omicore/src/lib.rs` | The host interface, and `command_plugin!`, the WebAssembly component a command plugin exports, and `exporter_plugin!`, an exporter's (File › Export) |
| `crates/omicore/src/edit.rs` | The record every run of an editable entry leaves in the design, and Edit part: the form that made a picked part reopened with its inputs, and the part changed in place (a plugin declares its editable entries; see the plugin guide) |
| `crates/omicore/src/fake.rs` | The fake SolidCraft host every plugin's native tests run against (the `fake` feature): components, the timeline, bodies, joints, the plugin's data, the design's parameters, box-shaped and meshed bodies whose faces, meshes, points and splits it answers for, print faces, hidden bodies, sketches read back and boxes' silhouettes projected into one, the Messages panel's lines, and whether a run is a preview |
| `tools/plugin_tests.py` | Writes a plugin's host tests from what its built zip makes in a headless SolidCraft |
| `tools/print_audit.py` | OmiGears' support-free audit: every entry, at its defaults and its hardest inputs, then OmiPrint's print check on each part standing on its print face ([what it found](docs/audits/omigears-support-free.md)) |
| `plugins/omigears/src/entries/` | OmiGears' commands: each one's form and how it builds what the form asks for |
| `plugins/omigears/src/edit.rs` | What OmiGears' oldest records (0.50.2's) mean; Edit gear itself is omicore's |
| `plugins/omiprint/src/entries/` | OmiPrint's commands: the printer profile (its form filled by a dialog hook) and its test pieces, print check, fastener holes and split |
| `plugins/omiprint/src/holes.rs` | What each kind of fastener hole cuts, in each print orientation, so that it prints without support |
| `plugins/omiprint/src/mesh.rs`, `analysis.rs` | A body's mesh as SolidCraft tessellates it (cut, sectioned, ray-cast), and the print check on it: overhangs, bridges, holes, walls, gaps, a slice pass, and the search for the best way up |
| `plugins/omiprint/src/cutting.rs`, `joints.rs` | Split's planner (Chopper's beam search for cuts that fit the bed, connectors placed last) and its joints, sized for the printer |
| `plugins/omiwheels/src/section.rs` | A wheel's geometry: the classes and wheel hexes, the rim's section with its bead seats, the tire's section and hollow, and the treads' lugs |
| `plugins/omiwheels/src/track.rs` | A track's geometry: the links' sides, knuckle cuts, window, horns and snap studs, the sprocket's pockets and roller-chain teeth, the loop and its link count, the wheels' and the tensioner's outlines |
| `plugins/omiwheels/src/entries/` | OmiWheels' commands: rims (with their beadlock rings and their tires), tires and their inserts, hubs, and track systems |
| `plugins/omimold/src/materials.rs` | The casting materials (Smooth-On's data, with sources), what to mix, and how each pairs with the mold it is cast in |
| `plugins/omimold/src/geom.rs` | A mold's frame, where it parts, where air gathers and resin goes in, and a tire's axis and fill |
| `plugins/omimold/src/entries/` | OmiMold's commands: printed molds, silicone mold boxes, tire ring molds, and the mold check |
| `plugins/omidrive/src/cardan.rs` | A universal joint's motion: its output angle and speed at a bend, the ripple, a double joint's error and Spicer's advisory |
| `plugins/omidrive/src/entries/` | OmiDrive's commands: shafts and telescoping pairs, universal joints, couplings, bearings and their housings, and adaptors |
| `crates/omicore/src/laser/` | Laser parts: the laser profile in the design's `laser_*` parameters and the diode material table, kerf compensation, panels drawn as rectangles less rectangles, the panels of finger, tab-and-slot and T-slot boxes, a single-stroke font, and a laser part built and named as the plugin guide says (`laser::build`, `role_name`) |
| `plugins/omilaser/src/entries/`, `pieces.rs`, `plates.rs` | OmiLaser's commands: the laser profile (its form filled by a dialog hook) and its test pieces, grid plates, decks, gaskets and trim templates, and boxes |
| `plugins/omilaser/src/gearing.rs`, `pockets.rs`, `nest.rs`, `dxf.rs` | Gears cut from sheet in laminated and stepped stacks (their teeth grown for the kerf by `SpurGear::grown_outline` in `crates/omicore/src/tooth.rs`), an engraving jig's pockets from a part's footprint, parts laid out on sheets, and the LightBurn DXF profile for SolidCraft's flat-pattern export (`plugins/omilaser/dxf/lightburn.json`) |
| `plugins/omilaser-export/src/roles.rs` | The role names laser parts' sketches carry (`<part> laser cut` and so on), which is how the exporter finds them |
| `plugins/omilaser-export/src/lbrn2.rs`, `svg.rs` | The LightBurn project and the laser SVG, and what the `.lbrn2` element names were checked against |
| `plugins/omilaser-export/src/geom.rs`, `plan.rs`, `layout.rs` | Sketch curves made into paths (fit splines as SolidCraft draws them), the LightBurn layers and their settings, and the parts' placement on sheets |

`./build.sh --plugin <id>` writes the plugin's `plugin.json` (`cargo run -p <id> --example
<id>-manifest`), runs the tests of omicore and the plugin, builds the component, and zips the
package: the manifest, the component, the licence, `THIRD-PARTY-LICENSES.txt`, and the icons and
pictures the manifest names, from the plugin's `icons/` and `pictures/` or omicore's (one in
neither fails the build). Everything else goes under `target/omi/<id>/`, and a copy of the zip
too: the package `tools/plugin_tests.py` and `tools/shots.py` install, whatever `--out` was, and
only while its version is the crate's. A relative `--out` is taken from the folder `build.sh` is
run in. When it finds `solidcraft-cli` (on the `PATH`, or named by `SOLIDCRAFT_CLI`; Windows
installs it in `C:\Program Files\SolidCraft`), it checks the package as Install does.
SolidCraft reads at most 64 KiB of manifest and 32 entries; a unit test fails past either. The
manifest defines a field that several entries ask for once, under `$defs`, and each entry writes
beside its reference only what it has otherwise (another default, title or condition).

Every field has help, its tooltip, that says what it does, in what unit and what a usual value is;
one whose README section explains more links to it ("More about this field"). A choice whose
options are easier to see than to read shows a picture of each, 512 × 384 PNGs in the plugin's
`pictures/`: OmiGears' `tools/make_pictures.py` draws them (SVG, then PNG with Inkscape). The bore
shapes and Made by are omicore's fields, so a plugin that has bores or fits carries their
`pictures/bore-*.png` and `pictures/fit-*.png`; a test checks that every picture a form names is in
the package, within SolidCraft's limits.

A plugin's `plugin-tests/` holds cases for `solidcraft-cli plugin test`, which installs the package in a
scratch folder and runs each entry in SolidCraft's own modelling kernel. Each case gives the
bodies and the volume to expect (each body's name, volume and box too, as cases are written now),
to 0.1 % or its own tolerance, and any values of the reply it names, and a case of an
input the entry refuses gives the reason it refuses it: what the entry made or said in SolidCraft
when the case was written, so a change to a profile shows. An OmiGears or
OmiDrive entry's defaults case names the parts SolidCraft laid on a print face, and every OmiWheels
and OmiPower case does, so a print face SolidCraft refuses fails it. A plugin's
`tools/make_plugin_tests.py` lists its cases and the designs they start from, and
`tools/plugin_tests.py` writes them from the built plugin, in a scratch plugins folder; run it
when a profile or a default changes, and read the diff. OmiGears' edit cases start from designs
that hold recorded gears (`recorded-*.sc`): saved by OmiGears 0.50.3, and kept so, a spur, a
herringbone, a bevel pair, a pair the user moved and a gearbox with its sun turned; a spur
recorded by OmiGears 0.50.2; and, saved by this build, a spur with a custom fit and one sized by a
diametral pitch, which scripts edit giving one input; printed spurs
start from designs whose printer profile makes holes 0.35 mm small (`printer-profile.sc`) or
leaves them to the slicer (`slicer-compensates.sc`). OmiWheels', OmiPower's, OmiPrint's,
OmiChassis', OmiMold's, OmiDrive's and OmiLaser's edit cases start from designs saved after their
runs, some moved, renamed or turned on their joints (a rim moved, a rim renamed, a wheel, a hub; a
battery holder with its lid slid open, a servo mount; test pieces, a plate's hole, a split beam;
an arm swung on its pin, a shock pushed in, the bellcrank and the rack steering turned, a beam
moved, a link, a knuckle steered, a bracket; a mold round a steering arm, a mold box, a ring mold;
a splined shaft and an adaptor moved, a dogbone plunged, a universal joint, a bearing, a
differential, a gearbox and an axle turned; a grid plate, a trim template, a living-hinge box, an
engraving jig and test pieces moved, a gear stack turned), and each plugin's `edit-part` case
expects `interactive_required`: headless SolidCraft opens no form. OmiDrive's and OmiLaser's are
written only when each body an edit makes is the one a new run of the edited inputs makes, moved
or turned the same way; OmiLaser's only when its sketches and components are named as that run
names them too, and OmiLaser Export, when it is built, writes the same LightBurn project of both.
With `--test`, a case that fails, or an entry no case covers, fails the build, and so does a
missing `solidcraft-cli`. An exporter's case exports a design from its `plugin-tests/` and
expects the reply's format and the file's size in bytes, which the exporter writes the same each
time; OmiLaser Export keeps the files its cases write in `exports/`.

`python tools/shots.py <id>` makes a plugin's pictures with SolidCraft itself, from its
`shots.json`: the images of its Workshop listing (the first is the cover) and the animations of
its README. Each is a scene the built zip makes in a headless design, in a scratch plugins folder,
coloured from one shared palette, framed on its outline and path traced, or drawn with edges as
the app draws it. Run it after `./build.sh --plugin <id>`, which renews only the package and its
zip in `target/omi/<id>/`: a shot's old image is deleted before it is made instead, and an image no
shot names is reported. The pictures go to `target/omi/<id>/images/`, with `contact-sheet.png`
beside them, and at a release to the plugin repository's `images/`. The script's own help
describes `shots.json`.

`host-check/` runs the packaged component inside SolidCraft's real runtime crate
(`craft-plugin-wasm`) with a host that records each command, and tries the largest inputs the
forms allow, and edits of them, against the fuel, memory and message-size limits. It expects a
SolidCraft checkout next to this repository:

```bash
git clone --depth 1 https://github.com/tangency-labs/solidcraft ../solidcraft
cd host-check && cargo run --release
```

`wit/plugin.wit` is copied unchanged from SolidCraft 0.50.0 (`crates/craft-plugin/wit/plugin.wit`,
MIT OR Apache-2.0): `craft:plugin@0.2.0`.

## How a plugin repository builds

Each plugin repository has:

- `core/`: this repository as a git submodule, pinned to the commit the plugin is built from;
- `build.sh`: builds `<id>-<version>.zip` from `core/` and checks its id and version against
  `solidcraft-workshop.json`;
- `solidcraft-workshop.json`, `workshop-description.md` and `images/`: its Workshop listing;
- `release-notes/`: one file for each release.

A plugin repository's `build.sh` runs `core/build.sh --plugin <id> --out <its folder> [--test]`,
which writes `<id>-<version>.zip` there. Until the workspace lands, `./build.sh` here builds
OmiGears, and omigears' `build.sh` falls back to it.

To release a plugin: set its version here and push; in its repository, move `core/` to that commit,
set the version in `solidcraft-workshop.json`, write the release notes, run `./build.sh --test`,
then tag `v<version>` and publish the release with the zip. The repository's `release.sh` (from
`templates/plugin-repo/`) does those last steps with the GitHub CLI: it builds the zip from `core/`
with the host tests, checks it and the listing, tags, pushes and makes the release
([the plugin guide](docs/plugin-guide.md#publishing-in-the-plugins-own-repository)). A
plugin's version follows the SolidCraft release it targets: 0.51.z for SolidCraft 0.51.

## How SolidCraft plugins work

- A plugin is a WebAssembly **component** plus `plugin.json`.
- It runs sandboxed: no WASI, no network, and fuel, memory, host-call and time limits. A command
  entry gets 30 s of its own computing (from SolidCraft 0.51, the work SolidCraft does for it
  does not count) and 256 host calls; an entry marked `"job": true` gets ten minutes and
  runs without a live preview.
- It can only call the SolidCraft commands listed in the manifest's `runtime.commands`, the same
  commands MCP clients use. If a command fails, the run stops and is rolled back, so this plugin
  checks every input before its first command and reads the design's names first.
- `runtime.entries` declares each entry's input schema. SolidCraft draws the form from it and
  calls the component's `execute(entry, params)`. A form previews its entry on a scratch copy of
  the design as you type.
- A plugin can keep its own data in the design (`storage@0.1`) and ask for a form to open, filled
  in, after its run (`forms@0.1`); Edit part (`omicore::edit`, Edit gear in OmiGears) is built
  from those two, and reads its records with `storage.get-document` in 1 MiB pieces.
- An exporter (`formats@0.2`) adds File › Export entries: SolidCraft calls its
  `export-file(slot, options)`, the plugin reads the design with read-only commands on a copy that
  is thrown away, and returns the file's bytes, which SolidCraft writes where the user chose. It
  reaches no file, opens no form, and in 0.51 can't read plugin data or per-user settings.
- A plugin holds at most 32 entries and a manifest of at most 64 KiB, and its entries are all
  commands, all importers or all exporters. SolidCraft has no dependencies between plugins: one
  plugin can run another only with the user's `plugin` permission and that plugin's exact
  approval, which changes with every update.

## License

[MIT](LICENSE): copyright 2026 bbonsen, who wrote Gears (up to 0.10.0), and omigamedev.
`wit/plugin.wit` is SolidCraft's plugin interface, copied unchanged and licensed by its authors
under MIT OR Apache-2.0.
