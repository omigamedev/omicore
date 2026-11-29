# OmiLaser Export: a SolidCraft plugin

Laser parts out of SolidCraft and into your laser software. OmiLaser Export adds two entries to
**File › Export**:

- **Export LightBurn project (.lbrn2)…**: a LightBurn project with every laser part of the design,
  each role on its own layer, the layers already set with your laser profile's power, speed and
  passes;
- **Export Laser SVG (.svg)…**: the same parts as an SVG in millimetres, cuts red, scores blue,
  engraving filled black, for LightBurn, K40 Whisperer, LaserGRBL or xTool's software.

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
| **Placement** | In rows on the sheet | **In rows on the sheet**: each laser part once, side by side in rows, the tallest first, from the sheet's lower left corner (where a diode laser's origin usually is). **Where the design lays them**: every placement of a part that lies flat and face up, where it lies, seen from above: the design's X and Y are the laser's |
| **Sheet width**, **Sheet height** | 400 × 400 mm | The sheet the rows fill: your laser's bed, or your material. Parts that don't fit go on another sheet, to the right of it; a part larger than the sheet gets one of its own, and a warning |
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
puts holes before outlines). Engraving fills all the layer's shapes together, so a hole in an
engraved region (the middle of an **O**) stays unburnt.

**Kerf, made up once.** `laser_kerf_in` says where:

- `geometry` (OmiLaser's default): the contours already follow the laser's path, outlines out and
  holes in by half the kerf, so every cut layer's kerf offset is 0;
- `layer`: the contours are as drawn, and the cut layer takes LightBurn's kerf offset of half
  `laser_kerf`; cut lines and sketches cut `as drawn` go on a cut layer of their own with none. A
  design with no `laser_kerf` the exporter can use (none, or one out of its range, 0.01 to 1 mm)
  gets no kerf offset at all, and a warning.

A sketch with settings of its own takes the next free layer, C03 onwards; when LightBurn's 30 run
out, the rest go on their role's layer, with a warning.

## The laser SVG

One page in millimetres: `width` and `height` in mm, matching the viewBox, so it imports at size
whatever DPI a program assumes (SolidCraft reads it back at size, too). The page is the box round
the parts with 1 mm to spare. Each role is drawn in its layer's exact LightBurn colour, so
LightBurn puts it on that layer: cuts as red strokes (#FF0000, C02), scores as blue strokes
(#0000FF, C01), engraving as black fills (#000000, C00, even-odd, so holes stay open). The same
colours suit **K40 Whisperer**: red is cut, blue is engraved as a vector, black is rastered.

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
- a profile setting out of its range, cutting, scoring or engraving on a tool layer (the role's own
  layer is used), two roles on one layer, notes on a layer LightBurn would cut (its output is turned
  off), or on a layer cutting, scoring or engraving uses (the notes go on T1);
- LightBurn running out of layers.

A design with no laser parts is refused, saying how OmiLaser names them.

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
  `Ry`), `Rect` (`W`, `H`, `Cr`) and `Group`, each with its `XForm`;
- `Notes` last; a setting or shape added after it is silently dropped.

## Source

OmiLaser Export is built from [omicore](https://github.com/omigamedev/omicore), the code all the
Omi plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omilaser-export/` there holds its slots, the role names, the writers and its tests.

```bash
git clone --recursive https://github.com/omigamedev/omilaser-export
cd omilaser-export
./build.sh          # builds omilaser-export-<version>.zip from core/
```

## License

[MIT](LICENSE).
