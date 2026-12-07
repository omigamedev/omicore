# OmiLaser Export: a SolidCraft plugin

Laser parts out of SolidCraft and into your laser software. OmiLaser Export adds two entries to
**File › Export**:

- **Export LightBurn project (.lbrn2)…**: a LightBurn project with every laser part of the design,
  each role on its own layer, the layers already set with your laser profile's power, speed and
  passes;
- **Export Laser SVG (.svg)…**: the same parts as an SVG in millimetres, cuts red, scores blue,
  engraving filled black, for LightBurn, K40 Whisperer, LaserGRBL or xTool's software.

A design laid out on sheets with OmiLaser's **Layout** is written sheet by sheet, and an engraving
jig's artwork goes on a layer of its own, which you turn on once the jig is cut.

![The laser parts of an RC rover exported as a laser SVG: red cuts, blue scores, black engraving](images/omilaser-export-landscape.png)

It is the exporter for [OmiLaser](https://github.com/omigamedev/omilaser), whose commands make the
laser parts: plates, finger-jointed boxes, gear plates and test pieces. SolidCraft allows one kind
of entry per plugin (commands, importers or exporters), so the exporter is a plugin of its own.
It reads the design and changes nothing in it; it asks for no file or network access.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiLaser Export's version follows the SolidCraft release
it targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omilaser-export-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omilaser-export/releases/latest). In SolidCraft
(desktop), open **Preferences > Plugins > Install plugin…** and pick it. The review lists what it
reads (the design's components, sketches and parameters); it changes nothing and asks for no file
or network access. Its plugin id is `omilaser-export`, and its two formats are
`omilaser-export.lbrn2` and `omilaser-export.svg`.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omilaser-export](https://github.com/omigamedev/omilaser-export). A newer one
shows **Update to …** on the plugin's card in **Preferences > Plugins**.

## Exporting

**File › Export › Export LightBurn project (.lbrn2)…** shows a short form, then asks where to save:

| Option | Default | What it does |
|---|---|---|
| **Placement** | In rows on the sheet | **In rows on the sheet**: each laser part once, side by side in rows, the tallest first, from the sheet's lower left corner (where a diode laser's origin usually is). **Where the design lays them**: every placement of a part that lies flat and face up, where it lies, seen from above: the design's X and Y are the laser's. Parts stacked over others (a laminated gear's layers, a box's lid over its base) can't be cut where they lie: they move to the right of what lies below them, 20 mm beyond it, so nothing in the file overlaps (see [Stacked parts](#stacked-parts)). Parts on OmiLaser's layout sheets go on those sheets only: see [Layout sheets](#layout-sheets) |
| **Sheet width**, **Sheet height** | 400 × 400 mm | The sheet the rows fill: your laser's bed, or your material. Parts that don't fit go on another sheet, to the right of it; a part larger than the sheet gets one of its own, and a warning. A layout sheet keeps the size Layout gave it |
| **Gap** | 3 mm | Between parts, and from the sheet's edges. Leave room for the kerf offset when LightBurn makes up the kerf |
| **Notes on the tool layer** | On | The parts' notes and each sheet's outline on LightBurn's tool layer T1, which it shows and never cuts (LightBurn project only) |

Scripts and agents export with `file.export`, with no form:

```json
{"command": "file.export", "params": {"path": "rover.lbrn2", "format": "omilaser-export.lbrn2",
  "options": {"placement": "rows", "sheet_width": 300, "sheet_height": 200, "gap": 4}}}
```

## Which parts it exports

An exporter can't read a plugin's own data yet (SolidCraft 0.51), so OmiLaser Export finds laser
parts by their sketches' names, as OmiLaser names them: each part is a component, drawn flat about
its own origin, holding a sketch for each thing the laser does to it:

| Sketch | What it holds | LightBurn layer |
|---|---|---|
| `<part> laser cut` | The closed contours cut through: the outline and its holes | Cut, C02 red, line |
| `<part> laser cut lines` | Single cut strokes that take away only the kerf: lines between pieces, a living hinge's slits | Cut, never offset for the kerf |
| `<part> laser score` | Lines marked, not cut: labels, scales, fold and centre lines | Score, C01 blue, line |
| `<part> laser engrave` | Closed regions filled (raster engraving) | Engrave, C00 black, fill |
| `<part> laser note` | Guides never sent to the laser: registration marks, notes | T1, never cut |
| `<jig> artwork laser score` | An engraving jig's artwork: what is engraved on the parts the jig holds | Jig artwork, C06 cyan, line, its output off |

A sketch's name may end with qualifiers: `as drawn` (cut exactly as drawn, never offset for the
kerf, as a kerf test piece must be), and its own settings, `<power>% <speed> mm/s`, then
`<n> passes` when more than one (`Engrave grid laser engrave 40% 30 mm/s`): that sketch then gets a
LightBurn layer of its own with them. Any sketch named this way is exported, whichever plugin or
person drew it. A part may be placed several times in the design (laid flat and in its assembled
box): its sketches are read once, in the part's own frame.

The sketches' lines, arcs, circles, ellipses and splines are written exactly: arcs as Béziers of
at most 45°, which stay within 4.2 millionths of their radius of the circle; fit splines as the
same cubic pieces SolidCraft draws through their points; control splines and conics closely
followed by short lines. Curves that meet end to end are joined into contours. Where three or more
meet, the contour is the outside of what they enclose, and a line no contour needs (an axis from
corner to corner, a line out of the outline) is cut as a line of its own: it never opens the
contour it touches.

**Centerlines.** SolidCraft 0.51 does not tell an exporter which lines are centerlines:
`sketch.inspect` says whether a curve is construction, and a centerline is not. So a centerline in
a laser sketch is exported as the line it is drawn as, and in `<part> laser cut` a mirror axis or a
centre line is cut through the part. Make such lines construction lines, or draw a centre line you
want marked in the part's `laser score` sketch. The exporter warns about a line that runs inside a
cut sketch's outline.

## Layout sheets

OmiLaser's **Layout** lays the laser parts out on sheets: each sheet a component, `Layout sheet 1`,
`Layout sheet 2`…, whose note sketch holds its outline, its margin and its label, and which holds a
copy of each part laid on it, while the parts stay where they were made. When the design has such
sheets, the exporter writes them, and the parts on them nowhere else, so nothing is cut twice:

| The design | In rows on the sheet | Where the design lays them |
|---|---|---|
| No layout sheets | Each part once, in rows on sheets of the size you give | Every placement lying flat and face up, where it lies; a part stacked over others to their right |
| Layout sheets | Each sheet with its parts where Layout put them on it, side by side from the origin (the first sheet's lower left corner there), 20 mm apart | Each sheet where Layout put it in the design, beside the parts |
| Parts on no sheet as well (laid out by picking some, or made after) | In rows on sheets of your size, to the right of the layout sheets | Where they lie, as without sheets |

Each sheet is one group in the LightBurn project, holding its outline, margin and label on the
notes layer T1 and each part's group, rather than a layer of its own: a LightBurn layer is one
cut setting, so the parts' cuts, scores and engraving stay on their roles' layers. Click a sheet
to select it whole, and cut it alone with the Laser window's **Cut Selected Graphics**. The
sheets lie side by side rather than on top of each other, so every one shows. In the SVG each
sheet is a group too (`<g>`, its title the sheet's name), side by side as in the project; it has
no outlines, as it has no notes. The notes list the sheets and the parts on each.

A part on a sheet that stands on its edge or lies face down there is left out, and a sheet that
lies nowhere flat and face up (in **Where the design lays them**) is left out with its parts:
both with a warning.

## Stacked parts

In **Where the design lays them** the file shows the parts as the design has them seen from above,
so parts lying one over another would be cut over one another: the layers of a laminated gear
from OmiLaser's **Gear plate**, glued up where they were made, or a box's lid over its base. The
exporter writes the parts a height at a time, the lowest first, each where it lies unless it lies
over something already written; then it moves, with the parts that overlap it at its height
(a part nested in another's hole stays in it), to the right of everything written so far,
20 mm beyond it. Layout sheets go first, each with its parts as Layout laid them; a part lying
over a sheet (made after the layout, in its place) moves off it the same way. So a three-layer gear comes out as three
gears side by side, the bottom one where it lies, and no two parts in the file overlap. The notes
name the parts that moved. **In rows on the sheet** never overlaps: it places each part itself.

## Engraving jigs

OmiLaser's **Engrave jig** makes a jig plate, `Engrave jig 2x3`, with pockets for printed parts and
two crosshairs scored at its corners, and beside it the jig's **artwork**, `Engrave jig 2x3 artwork`:
what is engraved on each part (serial numbers, a text, a logo), in the jig's own frame, and the
crosshairs again on T1. The jig is cut from sheet; the artwork is engraved on the parts the jig
holds. The exporter keeps them apart:

- the artwork's scoring goes on a layer of its own, **Jig artwork**, C06, cyan, with the profile's
  score settings, its output off;
- it goes over its jig wherever the jig goes: on the jig in rows, on each placement of the jig
  where the design lays it, on the jig's place on a layout sheet. Its own placement in the
  design is not used;
- the crosshairs scored on the jig stay on the score layer, C01, and are cut with it; the
  artwork's crosshairs stay on T1, never cut.

So the project cuts the jig as it opens. Leave the jig on the bed, drop a part in each pocket,
then turn **Jig artwork**'s output on and the jig's layers off, set its power for the parts'
material, and engrave (with Print and Cut on the two crosshairs, or the jig in the bed's origin
corner). The artwork's targets on T1 are LightBurn's to show and never cut.

An artwork is told by its name, `<jig> artwork` (a second jig's `Engrave jig 2x3 artwork (2)`,
its jig `Engrave jig 2x3 (2)`), and by having nothing cut. When its jig is written nowhere (renamed,
or standing on its edge), it is placed as a part of its own, still on its layer.

## Layers and settings

The design's **laser profile** sets each layer: OmiLaser's `laser_*` parameters, which its
**Laser profile** command writes (a 10 W diode cutting 3 mm birch plywood to start with). The
exporter takes what the design holds:

| Parameters | In the project |
|---|---|
| `laser_cut_power`, `laser_cut_speed`, `laser_cut_passes` (and the same for `score` and `engrave`) | Each layer's power (%; LightBurn's minimum and maximum power alike), speed (mm/s) and passes |
| `laser_engrave_interval` | The engrave layer's fill interval, mm |
| `laser_layer_cut`, `laser_layer_score`, `laser_layer_engrave`, `laser_layer_note` | The layer of each role: C02, C01, C00 and T1 unless the design says otherwise. Cutting, scoring and engraving take C00 to C29, since LightBurn never outputs its tool layers T1 and T2 |
| `laser_kerf`, `laser_kerf_in` | Where the kerf is made up: see below |

A setting the design lacks is left to LightBurn, which then uses its own for that layer; a design
with no laser profile at all exports with a warning saying so. (The plan was to keep cut settings
per user with SolidCraft's `user-storage@0.1`, but SolidCraft 0.51 gives exporters no user storage:
the design's profile is the one source.)

The layers run in this order, which the project's priorities set: engraving, scoring, the cut
layers with settings of their own, then the main cut, so parts don't drop out of the sheet before
their slits and holes are cut (within a layer, LightBurn's **Cut inner shapes first** optimisation
puts holes before outlines), then a jig's artwork, its output off. Engraving fills all the layer's shapes together, so a hole in an
engraved region (the middle of an **O**) stays unburnt.

**Kerf, made up once.** `laser_kerf_in` says where:

- `geometry` (OmiLaser's default): the contours already follow the laser's path, outlines out and
  holes in by half the kerf, so every cut layer's kerf offset is 0;
- `layer`: the contours are as drawn, and the cut layer takes LightBurn's kerf offset of half
  `laser_kerf`; cut lines and sketches cut `as drawn` go on a cut layer of their own with none. A
  design with no `laser_kerf` the exporter can use (none, or one out of its range, 0.01 to 1 mm)
  gets no kerf offset at all, and a warning.

A sketch with settings of its own takes the next free layer, C03 onwards; when LightBurn's 30 run
out, the rest go on their role's layer, with a warning. A jig's artwork is on C06, cyan, kept
apart from the profile's layers, from the C03 green and C07 OmiLaser's DXF profile uses, and from
T1's orange; in a design with an artwork, sketches with settings of their own skip C06. When the
profile puts a role on C06, the artwork takes the first free layer.

## The laser SVG

One page in millimetres: `width` and `height` in mm, matching the viewBox, so it imports at size
whatever DPI a program assumes (SolidCraft reads it back at size, too). The page is the box round
the parts with 1 mm to spare. Each role is drawn in its layer's exact LightBurn colour, so
LightBurn puts it on that layer: cuts as red strokes (#FF0000, C02), scores as blue strokes
(#0000FF, C01), engraving as black fills (#000000, C00, even-odd, so holes stay open), and a jig's
artwork as cyan strokes (#00E0E0, C06). The same colours suit **K40 Whisperer**: red is cut, blue is
engraved as a vector, black is rastered; it rasters the artwork's cyan too, so recolour it blue to
score it as a vector.

An SVG carries no settings: set them in your laser software. Notes are left out, since other
programs would engrave them. A design that makes up the kerf on the layer exports its outlines as
drawn, with a warning: set the kerf offset in your laser software, or make up the kerf in the
geometry.

## Warnings

What the exporter could not place goes in the file itself: a LightBurn project with warnings shows
its notes as it opens, and an SVG carries them in its description. They also go to SolidCraft's
log. The notes start with what was exported: the parts, the sheets, the
profile and each layer's settings. It warns about:

- a sketch that names a laser role but whose qualifiers don't read (`Plate laser cut 3 passes`), or
  whose name goes on after the role (`Plate laser cut 2`, `Plate laser engrave 40% 30mm/s`);
- a sketch that does not lie flat in its part, or holds curves it can't follow;
- an open contour on the engrave layer (it can't be filled: left out) or the cut layer (cut as a
  line, with no kerf offset);
- a line that runs inside a cut sketch's outline, which is cut through the part (a centerline, say:
  see **Centerlines** above);
- a part larger than the sheet, or one that lies nowhere flat and face up (in **Where the design
  lays them**);
- a part standing on its edge or face down on a layout sheet, or a layout sheet that lies nowhere
  flat and face up (in **Where the design lays them**);
- a profile setting out of its range, cutting, scoring or engraving on a tool layer (the role's own
  layer is used), two roles on one layer, notes on a layer LightBurn would cut (its output is turned
  off), or on a layer cutting, scoring or engraving uses (the notes go on T1);
- LightBurn running out of layers.

A design with no laser parts is refused, saying how OmiLaser names them. So is one of more than 200
laser sketches, before any is read: SolidCraft gives a plugin run 256 host calls, and reading a
sketch takes one. The log lists the first 20 warnings and how many more there are; the file's notes
list them all.

## The .lbrn2 format

LightBurn does not document its project format; it is XML, and its staff tell developers to read
it. The element names OmiLaser Export writes were checked against projects LightBurn itself saved,
from public repositories: LightBurn 0.9.24, 1.0.02, 1.0.06, 1.1.03, 1.3.00, 1.3.01, 1.4.00 and
1.6.00 (RC cases, enclosures, workshop jigs), and the format probes Nestbolt saved with LightBurn
2.1.01, one for each device origin and each layer mode; and against what boxes.py and LaserPost
(MIT) write. In short:

- `LightBurnProject` with `FormatVersion="1"`; `MirrorX`/`MirrorY` record the device's origin
  (both `False`: lower left) and never move a shape; coordinates in mm, Y up;
- a `CutSetting` per layer before the shapes: `type` `Cut` (line), `Scan` (fill), `Offset`
  (offset fill) or `Tool` (T1 and T2, indices 30 and 31); its settings as children with a
  `Value`: `index`, `name`, `minPower`/`maxPower` (%), `speed` (mm/s, whatever units LightBurn
  shows), `kerf` (mm, outward positive), `numPasses`, `priority`, `interval`, `scanOpt`,
  `doOutput`;
- `Shape` elements: `Path` (`VertList` vertices `V<x> <y>` with Bézier controls `c0x…c0y…` out
  and `c1x…c1y…` in, `c0x1`/`c1x1` for none; `PrimList` of `L<a> <b>` and `B<a> <b>`, or
  `LineClosed` for a polygon; an open polyline has its lines written out, `L0 1L1 2`, as
  LightBurn 1.0.06, 1.1.03 and 1.3.00 save one, where 0.9.24 wrote `LineOpen`), `Ellipse` (`Rx`,
  `Ry`), `Rect` (`W`, `H`, `Cr`) and `Group`, each with its `XForm`; a layout sheet's `Group`
  holds its parts' groups among its `Children`, a group of groups;
- `Notes` last; a setting or shape added after it is silently dropped.

## The Omi plugins

OmiLaser Export is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| **OmiLaser Export** | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiLaser Export is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omilaser-export/` there holds its slots, the role names, the writers and its tests. Changes to
the plugin are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omilaser-export
cd omilaser-export
./build.sh          # builds omilaser-export-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
