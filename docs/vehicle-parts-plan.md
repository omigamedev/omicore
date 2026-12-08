# Plan: printable vehicle parts for OmiGears, on SolidCraft main

Status: milestones 0 to 9 are implemented on batch-2 (2026-11-29). Written 2026-11-28. Revision 4
is the latest; where revisions disagree, the later one wins.

## Revision 4 (2026-11-29): SolidCraft 0.52

SolidCraft 0.52.0 came out on 29 November as a **prerelease**. The nine 0.51.0 plugins already run
on it unchanged: every host case of all nine passes on 0.52.0 as on 0.51.2, and each package passes
its `plugin check`. This revision lists what 0.52 adds that the plugins can use, to start once
0.52 is a stable release. Milestone "10 · SolidCraft 0.52" tracks it, with issues
[#65](https://github.com/omigamedev/omicore/issues/65) to
[#72](https://github.com/omigamedev/omicore/issues/72).

### R4.1 When, and which version

- **Start when 0.52.0 (or a later 0.52) is a stable release.** Until then the 0.51 line stays on
  0.51 features, and its releases keep working on 0.52.
- **A static import or a new manifest field needs `min_host_version` 0.52.0.** SolidCraft 0.51
  refuses a manifest field it doesn't know, and a component that imports `limits` can't load on
  0.51; listing a capability as optional doesn't help. A plugin that uses one moves to its 0.52.x
  line (version 0.52.0, as x.y follows SolidCraft's major.minor). A plugin that uses none can stay on
  0.51.x.
- *Open question:* the update check offers a plugin's latest release to everyone. On SolidCraft
  0.51, a 0.52.0 release would be offered and then refused for its `min_host_version`. The release
  notes should say so.

### R4.2 What to adopt

| 0.52 feature | What the plugins do with it | Plugins | Needs 0.52 |
|---|---|---|---|
| **Hints under fields.** A dialog hook's `hint` is drawn as a muted line under its field (0.51.2 shows it only as a tooltip) | Live computed values next to the inputs, as `printer` and `laser` already do. Gears: pitch and outside diameters, centre distance to the mate, contact ratio, and a warning for undercut or thin teeth. Wheels: tire outside diameter. Drive: overall ratio. Chassis: Ackermann and full-lock angles, shock stroke and compressed length. Power: holder outside size and pack voltage. Laser: box inside and outside sizes. Print: screw length to buy. At most 1024 bytes per hint; the hook runs read-only on a smaller budget | All | No: the hook already works on 0.51, so this can ship first |
| **Install from URL.** Preferences › Plugins › Install from URL… takes `omigamedev/<id>`. It needs a stable, versioned release with exactly one plugin `.zip`, checked against GitHub's sha256 digest | Each README gets an Install line for it. `release.sh` already makes one `<id>-<version>.zip` in a stable release; it should also refuse to publish when a second `.zip` is attached | All | No (a reader on 0.52 can use it with today's releases) |
| **`craft:host/limits@0.1.0`.** `get()` returns `fuel`, `memory-bytes`, `fuel-left` and `deadline-ms` | An omicore budget helper. The heavy commands check it before each costly stage, and then coarsen their sampling or stop with a reply that names what was finished. Today SolidCraft ends the run instead. This also settles the `mesh::read` tolerance up front. Commands: print-check, mold-check, split, OmiLaser's gear-plate, OmiWheels' track, and OmiGears' worm and hypoid | OmiPrint, OmiMold, OmiLaser, OmiWheels, OmiGears | Yes: a static import, and `host@0.1` required |
| **Exporters write several files** (`"output": "files"`: a zip the app writes as a folder or a `.zip`) | OmiLaser Export gains "one file per sheet" slots: `sheet-1.lbrn2`… or `sheet-1.svg`…, plus a cut list naming each sheet's material, thickness and layer settings. The single-file slots stay | OmiLaser Export | Yes: a new manifest field |
| **Thread flank angle and start offset** (threads are also twice as fast) | Printed threads that mate printed threads get a 90° profile. On an upright axis its flanks sit at 45° and meet the overhang rule, while a 60° thread's flanks sit only 30° from flat. Bought screws and nuts keep metric 60°. A start offset lets a cap or collar stop at a set angle (the shock cap's flats line up), and lets a thread carry on across a split seam. Host cases need new times once threads run faster | OmiChassis (shock), OmiPrint (printed threads, split), OmiDrive (gearbox) | Yes: new command fields |
| **Placed components map thread limits, plane origins and body names into the part's frame** | Test the workarounds for parts made inside a moved or rotated component (and whether `solid.hole` there is fixed). Remove the ones 0.52 makes unnecessary, and add a host case for each command inside a rotated component | omicore, all | Yes, once a workaround is removed |
| **Split Body along sketch curves; two-sided and symmetric tapered extrudes** | `split` cuts curved and dovetail seams straight along a sketch curve. OmiMold gets parting lines that follow a curve, and double-tapered keys and sprues drafted both ways from the parting plane in one feature | OmiPrint, OmiMold | Yes: new command fields |
| **Picture grid.** Tiles show two lines of title, and a long title keeps its start and its end; typing a search hides the big picture | Read every option title in the picture grids: the word that tells options apart should come first or last | All | No |
| **Windows reinstall.** Installing over an installed plugin retries "Access is denied" for about 2 s | The READMEs can drop "remove the old version first" for 0.52 | All | No |

### R4.3 Not used, and why

- **Panel layout files.** Our plugins have no panels, and the files are not for command forms.
  They don't relieve the 64 KiB `plugin.json` cap either, so OmiGears (61.8 KB) stays the tight one.
- **Plugin data in exporters.** `needs_plugin_data` is accepted, but exporters still don't receive
  the data. OmiLaser Export keeps finding laser parts by their role names (R3.4).
- **Workshop index (RFC 0017).** This is a design document only, not shipped yet. When it lands,
  each plugin needs one listing (`id`, `repo`, `tier`, `kind`, `summary`, `tags`, `licence`,
  `homepage`, `sources`) taken from its `solidcraft-workshop.json`. Our `<id>-<version>.zip`
  assets and `updates.github` already match its rules.
- **Transform Face, edge-flange bend offsets, Coil with triangle grooves, importers asking before
  reading neighbouring files.** None of them fits a part we make. Coil is worth a timing test against
  OmiGears' worm before it is set aside.

### R4.4 Testing

`tools/test_all.sh` runs against any CLI (`SOLIDCRAFT_CLI`). `SOLIDCRAFT_SETTINGS_DIR` keeps a
second CLI's settings apart. Until the 0.52 line exists, every release candidate is tested on both
0.51.2 and 0.52. After that, the 0.52.x line is tested on 0.52 only.

## Revision 3 (2026-11-28): fasteners, splitting, molds, laser, and the repositories

The visual plan, with drawings and parameter tables, is updated to match:
[docs/visual-plan.html](visual-plan.html). This revision rests on four new research notes in
[`research/notes/Fasteners splitting molds and laser/`](research/notes/Fasteners%20splitting%20molds%20and%20laser/).
Numbers below come from them unless marked *proposal*.

### R3.0 What changed

- **The repositories exist** (decisions of 2026-11-28: the old repository archived, plugin
  repositories named by plugin id, all public):

  | Repository | Holds |
  |---|---|
  | [omicore](https://github.com/omigamedev/omicore) | All the code, this plan and its research, the issues and the milestones |
  | [omigears](https://github.com/omigamedev/omigears) | OmiGears' Workshop listing, pictures, release notes and build; `core/` pinned. Re-hosts the 0.50.3 release, byte for byte |
  | [omiprint](https://github.com/omigamedev/omiprint), [omiwheels](https://github.com/omigamedev/omiwheels), [omidrive](https://github.com/omigamedev/omidrive), [omichassis](https://github.com/omigamedev/omichassis), [omipower](https://github.com/omigamedev/omipower), [omimold](https://github.com/omigamedev/omimold), [omilaser](https://github.com/omigamedev/omilaser), [omilaser-export](https://github.com/omigamedev/omilaser-export) | Each plugin's listing and build, `core/` pinned; filled in at its first release |
  | [omigears-legacy](https://github.com/omigamedev/omigears-legacy) | Archived: the code and the releases up to 0.50.3 as they were |

- **OmiPrint grows** to `printer`, `print-check`, `fastener` (R3.1), `split` (R3.2) and `edit`.
- **Two new plugins, and an exporter:**
  - OmiMold (R3.3): `mold`, `mold-box`, `ring-mold`, `mold-check`, `edit`.
  - OmiLaser (R3.4): `laser`, `plate`, `box`, `gear-plate`, `engrave-jig`, `layout`, `edit`.
  - OmiLaser Export: an exporter that writes LightBurn projects and laser SVGs. **SolidCraft allows
    one kind of entry per plugin** (all commands, all importers or all exporters), so it cannot
    live in OmiLaser.
- **The phases are now omicore's milestones** (R3.5).
- **Laser defaults are for a diode laser** (blue, 5–40 W), the user's machine.

**SolidCraft already does much of this** (checked on main, 2026-11-28):
- `solid.hole` makes ISO 273 clearance holes (close, normal or loose fit). It also makes
  counterbores and countersinks for ISO 4762, ISO 7380-1 and ISO 10642 heads, and puts two
  printed bridge layers under a counterbore (`bridge`). Tapped holes can be cosmetic or modelled.
- `solid.thread` models metric and trapezoidal threads. Its `to_bottom` option runs a thread to
  the bottom of a blind hole, as a printed part wants.
- `solid.split_body` cuts by a plane, a face or a sketch line.
- `solid.combine` cuts with an `offset` that leaves a clearance round the tool, sharp or rounded.
- `solid.draft` and `inspect.draft` cover draft along a pull direction.
- `sheet.recognize` turns an even plate into a sheet body. It keeps engraved recesses as
  *pockets*, and `sheet.export_dxf` writes them on their own layer for a laser to mark. A **DXF
  profile** sets each role's layer and colour.
- `sketch.export_svg` / `sketch.export_dxf` save a sketch at 1:1 in millimetres.
- Exporter plugins (`formats@0.2`) return a file's bytes for File › Export; they read the design
  with read-only commands.

### R3.1 Fasteners: the `fastener` command and the core tables

Every Omi part that takes a screw uses the same core tables (section 4.3 grows into them). OmiPrint's
`fastener` puts any of these holes on any face of any body, singly or in a pattern on the grid.
It wraps `solid.hole` where that already does the job, and adds the rest.

**Types** (icon buttons): clearance · counterbore · countersink · heat-set insert · nut trap ·
self-tapping pilot · tapped (printed thread) · slot.

| Parameter | Default | Range or choices |
|---|---|---|
| Size | M3 | M2, M2.5, M3, M4, M5, M6 (imperial #4-40 and #6-32 later) |
| Fit (ISO 273) | normal | close · normal · loose |
| Head | ISO 4762 socket | ISO 4762 socket · ISO 7380 button · pan (ISO 7045 or DIN 7985, whichever is larger) · countersunk 90° (ISO 10642, ISO 7046) · 82° (imperial) |
| Head sink | 0.5 | 0–2 |
| Insert | M3 × 5.7 | the insert table below, or custom {L, D1, D3, wall} |
| Nut | ISO 4032 hex | ISO 4032 · ISO 4035 thin · DIN 985 nylon-insert · DIN 562 square |
| Nut entry | from the face | from the face · side slot |
| Self-tapping screw | PT 3.0 | PT/Delta-PT 2.2–5.0, or a metric machine screw by thread engagement |
| Thread engagement (machine screw in plastic) | 0.7 | 0.5–0.85 |
| Depth | through | through · blind · to a face |
| Entry bevel | 0.4 × 45° | 0–1 |
| Bed-side chamfer | 0.3 × 45° | 0–0.6 |
| Bridge layers over a void | auto (2) | 0 · 1 sacrificial · 2 · 2 + 2 under a bearing head |
| Hole compensation | from the printer (0.2) | 0–0.3; 0 when the slicer compensates |
| Boss | off | on: outer Ø from the tables, with optional 45° gussets |
| Pattern | single | single · grid pitch · circle · rectangle |

**Heat-set inserts** (CNC Kitchen and Ruthex sizes). The CAD hole is D3 + hole compensation, and
CNC Kitchen's test of about 50 inserts found 4.2 mm best for M3. A blind hole is L + 1 deep, and
also at least the insert depth + the screw's protrusion + 0.5.

| Insert | L | D1 | CAD hole | Blind depth | Boss Ø |
|---|---|---|---|---|---|
| M2 × 3 | 3.0 | 3.6 | 3.4 | 4.0 | 6.2 |
| M2.5 × 4 | 4.0 | 4.6 | 4.2 | 5.0 | 7.8 |
| M3 × 5.7 | 5.7 | 4.6 | 4.2 | 6.7 | 7.8 |
| M3 × 3 (short) | 3.0 | 4.6 | 4.2 | 4.0 | 7.8 |
| M3 × 5 × 4 (Voron) | 4.0 | 5.0 | 4.6 | 5.0 | 8.2 |
| M4 × 8.1 | 8.1 | 6.3 | 5.9 | 9.1 | 10.5 |
| M5 × 9.5 | 9.5 | 7.1 | 6.7 | 10.5 | 12.3 |
| M6 × 12.7 | 12.7 | 8.7 | 8.3 | 13.7 | 15.3 |

The M4 to M6 holes and the Voron insert's wall are CNC Kitchen's datasheet figures, which `omicore::hardware`
uses; they are a little larger than the research notes' table.

- Axis vertical, opening upward, is best.
- A hole opening on the bed gets a 0.3 × 45° chamfer and a 90° cone at its blind end.
- The reply gives the iron temperature: PLA 225–240 °C, PETG 245 °C, ABS and ASA about 265 °C.
- Torque: an M3 insert holds 3–4 N·m (the screw fails first); M3 driven straight into PLA holds
  about 1 N·m.
- No inserts in TPU: use a through-bolt and nut.

**Counterbores for pan heads** are max(head Ø) + 1.0 wide and max(head height) + 0.5 deep, plus
hole compensation. M2 5.0 × 2.2 · M2.5 6.0 × 2.6 · M3 7.0 × 3.0 · M4 9.0 × 3.8 · M5 11.0 × 4.45 ·
M6 13.0 × 5.3.

**90° countersinks** are the head's theoretical Ø + 0.3, so the head sits about 0.15 below flush.
- ISO 7046-1: M2 4.7 · M2.5 5.8 · M3 6.6 · M4 9.7 · M5 10.7 · M6 12.9.
- ISO 10642: M3 7.0 · M4 9.3 · M5 11.5.

A countersink opening on the bed prints up to 90° included (45° from vertical). Wider ones warn
and fall back to 90°.

**Nut traps** (before hole compensation). Width across flats is s + 0.2 for a snug press-in and
s + 0.3 for a side slot. Depth is the nut height + 0.3, rounded up to whole layers.

| Size | s | Across flats, snug | Across flats, slot | ISO 4032 depth | ISO 4035 depth | DIN 985 depth |
|---|---|---|---|---|---|---|
| M2 | 4.0 | 4.2 | 4.3 | 1.9 | 1.5 | 3.1 |
| M2.5 | 5.0 | 5.2 | 5.3 | 2.3 | 1.9 | 4.1 |
| M3 | 5.5 | 5.7 | 5.8 | 2.7 | 2.1 | 4.3 |
| M4 | 7.0 | 7.2 | 7.3 | 3.5 | 2.5 | 5.3 |
| M5 | 8.0 | 8.2 | 8.3 | 5.0 | 3.0 | 5.3 |

- A side slot runs past the screw axis by s/2. Its flat ceiling is a bridge of 5.8 / 7.3 / 8.3 mm
  (M3 / M4 / M5): over the 5 mm guideline, so it warns, but it prints with full cooling.
- A hex lying down (horizontal axis) has a flat on top: a 0.577 × across-flats bridge (M3 3.3).
- Nut traps, not inserts, for TPU and for parts that must come apart often. Use nylon-insert or
  thin nuts where vibration matters.

**Self-tapping pilots.** The pilot is the factor × d + hole compensation. Factors come from
EJOT's PT table: PLA and ABS 0.80, ASA 0.78, PETG 0.75. The boss is 2 d, engagement 2 d, the
entry relief 1.05 d, and the hole goes at least 0.5 d past the screw. **A metric machine screw
straight into plastic** takes a printed hole of d − 0.7 × 1.0825 P (CAD M3 2.82). It comes with a
0.1 mm test ladder, and its reply warns of the 1 N·m limit.

**Printing without supports:**
- *Hanging hole* (NopSCADlib's recipe), where a hole continues over a void (a nut pocket, an
  insert pocket, a slot or a counterbore opening on the bed):
  1. one layer of two bridges leaving a slot as wide as the hole;
  2. one crossing layer making a square;
  3. an octagon, then a 16-gon, then the round hole.

  Bridges run at ±45° on alternate layers, and the void's top snaps to the layer grid.
- *Teardrop* for every horizontal hole: the flat is 0.828 R wide, or the point rises to 1.414 R.
  Add half a layer for slicing steps. Truncated for holes of 5 mm and more; pointed for small
  ones. Never for a press fit.
- Blind holes facing the bed end in a 90° cone, not a 118° drill point.
- Slots: a stadium when vertical, a hull of two teardrops when horizontal.

**Printed threads:** M6 and up only, axis vertical, a 45° start chamfer, the clearance taken off
the male thread. Use `solid.thread` with `to_bottom`. A 60° metric flank overhangs 60° with the
axis vertical, so the reply suggests a buttress or a 90° profile for printed-only pairs.

### R3.2 Splitting parts that are too big: the `split` command

**Modes:**
- **Fit the bed:** automatic. The envelope is 250 mm for the P2S, 256 mm less margins.
- **Planes:** you place up to 6 cuts.
- **Grid:** for plates.

**The automatic search** is Chopper's idea (Luo et al., 2012), re-implemented:
1. Candidate planes come from the body's main axes, its symmetry and about 30–130 directions,
   offset every 5 mm.
2. A candidate is rejected when:
   - a piece fits no allowed orientation;
   - a cut section cannot hold 2 connectors with their margins;
   - a face nearly parallel to the cut lies within 1.5 connector diameters of it (a sliver);
   - it passes through a zone you mark as no-cut (bearing seats, screw bosses, hinge lines).
3. Candidates are scored on part count, bed use, seam visibility (undersides and panel lines
   are cheap), symmetry, and the overhang area left in each piece's best orientation.
4. A beam search of width 4 always cuts the largest piece next.
5. Connectors are placed last.

**Orientation.** Each piece stands on its largest cut face, which must pass the print check: no
overhang past the limit, and nothing starting in mid-air. Failing that, it stands on the opposite
face, then turns 90°, and only then is another cut added. Joint axes are normal to the cut, so
they print vertical and round.

**Joints:**

| Joint | Use | Default geometry | Clearance (diameter) |
|---|---|---|---|
| Printed dowel, separate (default) | Alignment and shear | Ø 5 (4–8), engagement 1.5 Ø each side, pin length 2 × engagement − 0.4. Two flats or an octagon. 0.5 × 45° end chamfers | Hole Ø + 0.2, engagement + 0.3 deep. Pins print lying down |
| Steel dowel | High shear, taken apart often | Ø 3 / 4 / 5 / 6 | Press −0.10–0, or Ø + 0.1 glued |
| Filament pin | Alignment only (shells) | 1.75 mm filament, engagement ≥ 4 | Hole 1.95 |
| Integral key (square, hex or pentagon) | One face must stay clean | Height ≤ width | 0.1 per side. Grows in Z, so alignment only |
| Sliding dovetail | Rails, removable modules | Flanks 1:6, or 30° from the normal | 0.1–0.2 per side. Slide axis vertical so the profile prints in XY |
| Jigsaw or dovetail edge | Flat plates printed flat | Tab neck ≥ 3 lines (1.4 mm), pattern 10–20 mm | −0.1 per side |
| Half-lap or splice plate, screwed | Load-bearing chassis seams | Overlap ≥ 3 × the plate, ≥ 2 screws, fastener tables | Clearance holes from R3.1 |
| Magnets | Removable covers and bodies | Disc pockets on layer boundaries | + 0.25 with grip nubs |
| Butt and glue | Cosmetic shells | With keys or splice tabs | n/a |

**Placement:**
- At least 2 connectors per piece of section, so a round pin cannot pivot.
- About 10 Ø apart.
- Edges at least max(Ø, 2 perimeters + 1 mm) from the outline.
- Never in line when the section allows.
- Thin shell walls (1.2–2 mm) get internal pads (≥ 3 Ø wide) or splice tabs instead.

The slicers' defaults (2.5 mm plugs, 0–0.2 clearance) are too small for RC parts: Hubs calls
printed pins under 5 mm weak. A plug standing out of a cut face prints as a vertical boss, weak
across its layers; a dovetail across a cut face can't stand on its cut face at all.

**Finish and report:**
- Cut-face edges get 0.5 × 45° chamfers (hiding elephant's foot and holding glue); hole mouths
  0.4 × 45°.
- Pieces and pins become components, each laid on its bed face and numbered (A1 ↔ A2) beside
  the seam.
- The reply suggests a glue by material: PLA takes CA, epoxy or acetone; PETG CA or epoxy, no
  solvent; ASA an acetone weld or CA. Near motors and ESCs, use heat-resistant CA or epoxy with
  keys, since plain CA keeps about 50 % of its strength at 80 °C.
- Seams belong where loads compress or pins carry the shear: never at a bending peak or
  mid-span. A glued butt seam reaches about 10 MPa at best.

### R3.3 OmiMold: molds for casting

Two routes:
- **(a) A rigid printed mold** you cast into directly. It needs draft and no undercuts.
- **(b) A printed master in a mold box** you pour silicone round. Silicone takes 90° walls and
  light undercuts.

Each half of a rigid mold prints with its parting face up. "No negative draft along the pull" is
then the same condition as "prints without supports", so one check covers both.

**`mold`**: a rigid printed mold from any body.

| Parameter | Default | Range or choices |
|---|---|---|
| Part | picked body | any body |
| Pull direction | automatic (least undercut) | X · Y · Z · a picked axis |
| Parting | at the silhouette | offset, or a picked plane |
| Pieces | 2 | 2 · 3 · 4 |
| Wall round the cavity | 6 (*proposal*: no source gave one) | 3–20 |
| Keys | 4, cone, asymmetric | 3–8; cone · hemisphere · rim |
| Key clearance | 0.15 | 0.1–0.3 |
| Sprue | Ø 10, 40 long, with a funnel | Ø 6–20, 30–50 long |
| Vents | automatic, Ø 1.5 at every local high point | Ø 1–3 |
| Fill | from the lowest point | bottom · top |
| Clamping | M3 bolts through flanges, nut traps, every 40 mm | M3 · M4 · clamps · none |
| Pry slots | yes | yes · no |
| Cast-in holders | none | pins that hold a nut, an insert or a hex hub in the cavity |
| Material | VytaFlex 30 | the material table, or custom |
| Shrink compensation | from the material | % per step, compounded through each mold |

- The reply gives:
  - the cavity and total volume;
  - the mass to mix (cavity + sprue + vents + funnel, × the mixed density), with parts A and B by
    weight and by volume;
  - pot life against the fill;
  - warnings: never heat-cure or post-cure in PLA (its heat deflection is 54 °C, and cures run at
    60–100 °C); prefer PETG or ASA molds for urethane plastics; keep exothermic sections thin
    (EpoxAcast 690 at most 3/8").
- Shrink compensation scales by 1 / (1 − s) per step. Smooth-Cast 300 shrinks 1 %, so without it
  a 50 mm part comes out about 0.5 mm short.

**`mold-box`**: a box for pouring silicone round a printed master.
- **Silicone thickness:** 13 mm over the highest point (Smooth-On's ½"), within 10–19.
- **Pieces:** one-part, or two-part with keys. Cut "zipper" molds use cuts at most 3–4 mm deep
  with 2 rows.
- **Pouring:** a pour spout and vents attached to the master, and a base plate with a standoff.
- **Box walls:** printed, or laser-cut with OmiLaser's `box`.
- **Reply:** the silicone volume and mass by material.

**`ring-mold`**: tires and other round parts. The outer ring holds the tread negative and is
split at the equator or into 2–4 sectors. A core forms the rim seat. The mold has a vent ring at
the top and a pour gate. OmiWheels' `tire` can hand it a tire body in the same design.

**`mold-check`**: a read-only check, like the print check.
- Undercuts along each piece's pull (`inspect.draft`).
- Air traps: local high points with no vent.
- Sections too thin or too thick for the material.
- Sharp internal corners.
- Silicone thinner than the minimum.
- Mold pieces that would need support.
- Key clearance.
- The material pairing: platinum silicone against inhibitors (sulfur clay, latex, tin silicone,
  fresh urethane or epoxy, under-cured resin prints); release agent; the print plastic's heat
  limit; pot life against degassing; shrinkage. FDM PLA and PETG are disputed inhibitors, so the
  check advises a test patch.

**Material table** (Smooth-On data: mix ratio by weight and volume, density, pot life, cure time,
hardness, shrinkage, viscosity):
- Silicones: Mold Star 15 Slow, Dragon Skin 10/20/30, OOMOO 30.
- Urethane rubbers: VytaFlex 20/30/40/60.
- Urethane plastics: Smooth-Cast 300/305/325.
- Epoxy: EpoxAcast 690.
- XTC-3D as a sealer.
- Custom.

Only the density is needed, since Smooth-On's "specific volume" is 27.68 / density. **RC tires**
are about 30–40A urethane for outdoor and crawler tires, and 60A for carpet; urethane bonds to a
PLA hub. TPU tires stay as the printed option (they grip less).

**Mold safety:** the reply includes ventilation, nitrile (not latex) gloves with platinum silicone, a
respirator for epoxy, vacuum for silicone (29 inHg) against a pressure pot for fast urethane
(60 psi), and no vacuum for EpoxAcast.

### R3.4 OmiLaser and OmiLaser Export

**Defaults are for a diode laser** (blue 450 nm, 5–40 W):
- **Kerf:** 0.10 mm (half-kerf 0.05), until the kerf test says otherwise.
- **Materials:** 3 mm birch plywood, 3 mm MDF (some labs ban it), dark opaque acrylic, card,
  felt, cork, vegetable-tanned leather, paper and PET film.
- **Blocked materials:** PVC and vinyl, artificial leather, ABS, polycarbonate (Lexan), HDPE,
  PTFE, polystyrene and polypropylene foams, fibreglass (G10, FR4), coated carbon fibre,
  neoprene, and self-adhesive or flame-retardant sheet.
- **Diode warnings:** clear, blue and white acrylic, and white or clear filament, will not cut
  or engrave.

| Command | What it makes |
|---|---|
| `laser` | The laser profile, as design parameters (`laser_*`): machine type (diode, CO2, fiber), kerf, sheet thickness, material, and LightBurn's layer for each role. Test pieces: LightBurn's vernier kerf test, a slot comb in 0.05 mm steps round the sheet thickness, a hole gauge (2, 3 and 4 mm pins, M3 clearance, bearing ODs), a finger-joint pair, and a colour swatch for engraving filament |
| `plate` | Flat parts from sheet: grid plates matching OmiChassis' blocks; decks with servo and strap slots; gaskets and pads (a picked face's outline, offset, with its bolt holes); trim templates for Lexan bodies (on card or plywood, since polycarbonate can't be lasered) |
| `box` | Finger-joint, tab-and-slot and T-slot boxes. T-slots hold captive M3 nuts, sized from R3.1 plus kerf. Lids, mounting holes on the grid, and living hinges in stock of 3 mm or less |
| `gear-plate` | Gears cut from sheet, from OmiGears' profiles: flanks offset out and bores in by half the kerf, two or more alignment-pin holes, keyed or D bores. A stack of layers can step each layer by t · tan β / r to approximate a helical or herringbone gear |
| `engrave-jig` | A jig plate with pockets fitting printed parts' footprints (clearance plus kerf) at known positions. The engraving artwork goes on each pocket, with registration crosshairs on tool layer T1. Every engraved face sits at one height, for focus, and the reply gives that height |
| `layout` | Lays sheet bodies out on a sheet (size, margin, gap). Marks each role: cut, score, fill engrave, and notes that are not cut |

Laser parts are sheet bodies (`sheet.recognize`), with engraved labels as pockets. SolidCraft's
own **Export Flat Pattern as DXF** then works with the **LightBurn DXF profile** OmiLaser ships.
LightBurn ignores DXF layer names and matches colours, so each role gets an AutoCAD colour that
maps to a single layer:
- cut: ACI 1 → C02 red;
- score: ACI 5 → C01 blue;
- fill engrave: ACI 3 → C03 green;
- cut text: ACI 6 → C07.

ACI 0, 7, 30 and 42 are avoided, because they map ambiguously.

**OmiLaser Export** adds File › Export › *LightBurn project (.lbrn2)* and *Laser SVG (.svg)*:
- **One file:** every laser part and layout in the design.
- **Layers:** each role on its layer, in LightBurn's exact palette (C00 #000000, C01 #0000FF,
  C02 #FF0000, C03 #00E000 … T1 #F36926).
- **Cut settings:** in the `.lbrn2`, each layer gets a `CutSetting` with speed, power, passes and
  kerf per material, kept per user with `user-storage@0.1`.
- **Kerf:** applied in the geometry or on the layer, never both.
- **Text:** written as outlines.
- **SVG:** `width` and `height` in millimetres, matching the viewBox. Red cut, blue score and
  black fill also suit K40 Whisperer.

The `.lbrn2` format is undocumented XML. boxes.py and LaserPost (MIT) write it; a project saved
from LightBurn settles the exact element names. Exporters cannot yet read a plugin's own data, so
the exporter finds laser parts by their role names.

### R3.5 Phases: omicore's milestones

| Milestone | Contents |
|---|---|
| 0 · Foundations | omicore as a workspace that builds every plugin. OmiGears on SolidCraft 0.51 (`plugin.preview`, no job-only previews). The scale and printer parameters. Hardware tables (R3.1). The support-free geometry kit: teardrops, hanging holes, chamfers. CI |
| 1 · OmiPrint | `printer`, `print-check`, `fastener`, `split`, `edit` |
| 2 · OmiWheels | `rim`, `tire` (TPU, insert, cast), `hub` |
| 3 · OmiDrive: driveline | `shaft`, `ujoint`, `coupling`, `bearing`, `adaptor` |
| 4 · OmiDrive: differentials, gearboxes, axles | `differential`, `gearbox`, `axle` |
| 5 · OmiChassis | `balljoint`, `arm`, `knuckle`, `shock`, `steering`, `block`, `bracket` |
| 6 · OmiWheels: tracks | `track` |
| 7 · OmiPower | `battery`, `motor-mount`, `servo-mount`, `tray` |
| 8 · OmiMold | `mold`, `mold-box`, `ring-mold`, `mold-check` |
| 9 · OmiLaser | `laser`, `plate`, `box`, `gear-plate`, `engrave-jig`, `layout`; OmiLaser Export |
| 10 · SolidCraft 0.52 | Revision 4: hints under fields, URL install, budgets, several export files, printed threads, split along curves. Starts when 0.52 is stable |
| Later | Section 6.3 and other vehicles |

Decided on 28 November ([#12](https://github.com/omigamedev/omicore/issues/12) and
[#13](https://github.com/omigamedev/omicore/issues/13)):
- **The grid: both.** The Omi grid, 10 mm at 1/10 and scaling with `omi_scale`, is the default.
  The 8 mm grid of building-block toys is a choice, fixed at every scale so their pins and axles
  fit.
- **Printed by default, bought parts always an option.** Every part prints complete by default,
  with printed pins, snaps, bushings, springs and shafts. Wherever a bought part could go, the
  form offers it and the part takes its seat or adaptor: screws and inserts, steel pins and
  shafts, bearings, springs, pivot balls.

## Revision 2 (2026-11-28): what changed

The visual plan, with a drawing, variations, parameters and ranges for every part, is at
<https://claude.ai/artifact/UD7LJXqd1TGWaKZScLTNvT>. Where this document's revision 1 conflicts with
it, revision 2 wins.

- **Scale.** One design parameter, `omi_scale` (1/8 to 1/28, or custom), sets every default. Sizes
  are the 1/10 reference × 10/N, rounded and kept above printable minimums. Fits, gaps, walls,
  bridges and the overhang limit never scale.
- **Printer.** The default profile is a Bambu Lab P2S with a 0.4 mm nozzle:
  - line width 0.42 and layer height 0.20;
  - build volume 256 × 256 × 256, so parts split above 250 mm;
  - overhang limit 46°.
- **Printed first** (replaces D5). Every mechanical part is printed:
  - pins, bushings, and bearings printed in place;
  - shafts lying flat;
  - balls on a flat;
  - springs with a diamond wire section;
  - snap and pin joining.

  Bought parts fit through adaptors:
  - bearings;
  - steel pins and shafts;
  - pivot balls;
  - springs;
  - 7/12/17 mm hex wheels;
  - servo horns.

  Motors, servos, cells and metal contacts are bought, and their mounts are sized from their
  drawings.
- **Building blocks only** (replaces D7):
  - `vehicle`, the `suspension` composer and the Vehicle workspace are dropped.
  - New `block` command: grid beams, plates, connectors, pins and axles at a scaled pitch.
  - Every mount and holder carries the same grid holes.
- **Federation** (replaces D1 and D2):
  - An `omicore` library repository. Each plugin repository holds `core/` as a pinned git
    submodule plus its own metadata, icons, tests and build script, and has its own release and
    Workshop listing.
  - The plugins:

    | Plugin | Commands |
    |---|---|
    | OmiGears | its 20 gear commands, unchanged |
    | OmiDrive | shaft, ujoint, coupling, bearing, differential, gearbox, axle, adaptor, edit |
    | OmiWheels | rim, tire, hub, track, edit |
    | OmiChassis | balljoint, arm, knuckle, shock, steering, block, bracket, edit |
    | OmiPower | battery, motor-mount, servo-mount, tray, edit |
    | OmiPrint | printer, print-check |
- **No plugin dependencies.** SolidCraft has none. One plugin can run another only with the
  `plugin` permission and that plugin's exact approval hash, which changes with every update. So
  nothing depends on anything at run time, and parts that build each other live in one plugin.
  Scale and printer numbers are shared as design parameters.
- **Open questions:** plugin names; printed joining or screws by default; an Omi grid (10 mm at
  1/10), the 8 mm toy-compatible grid, or both; the order of phases (OmiPrint and core first, then
  wheels).

Sources:
- Every dimension, formula and design rule comes from the research report
  [`research/Printable RC vehicle mechanics.md`](research/Printable%20RC%20vehicle%20mechanics.md)
  (about 280 sources) and its notes in [`research/notes/Printable RC vehicle mechanics/`](research/notes/Printable%20RC%20vehicle%20mechanics/).
- Items marked **SolidCraft** come from SolidCraft's own source and documentation on `main`
  (commit 89a44fef47, 2026-11-28).
- Items marked *proposal* are my design choices where no source gave a number.

---

## 1. In one page

**The idea.** Make OmiGears' approach work for whole vehicles. Each command builds real parts as
components, joins them so the assembly moves, and checks the mechanism with numbers. The research
found no tool that does this; existing RC generators stop at single wheels, hubs and tires. The
research also gives the rule every durable printed car converged on: **print the housings, arms,
cases and rims; let bought steel pins, shafts, balls, springs and bearings carry the concentrated
loads.**

**What gets built:**

- **Wheels:** rims (presets per class), hex hubs, TPU tires and inserts, and moulds to cast tires.
- **Driveline:** shafts in every profile (round, D, double D, hex, square, keyed, splined) and
  telescoping shafts; universal joints, single and double; dogbones, CVDs and couplings; bearing
  housings.
- **Differentials, gearboxes and axles:**
  - differentials with the ring gear at the side or the centre, open, locked or spur-gear;
  - RC gearboxes with slippers and two speeds;
  - beam, portal and stub axles.
- **Corners:**
  - ball joints, rod ends and links, wishbones and knuckles, shocks;
  - steering whose linkage is solved for the Ackermann you ask for;
  - a whole-corner and solid-axle link assembler.
- **Tracks:** links, sprockets, idlers, road wheels and tensioners.
- **Power and chassis:** battery holders (AA, AAA, 9V, Li-ion and more) with parametric contacts,
  LiPo trays, DC motor mounts, servo mounts, brackets, chassis plates and frames.
- **Tools:**
  - **Print check**, which finds what would need support and says how to fix it;
  - a **Printer** profile with calibration coupons;
  - a **rolling-chassis** command that lays out a whole vehicle from a class preset.

**Every part prints without supports,** using only bridges and slopes within the printer's limit.
Every part marks its print face, lists the hardware to buy, and reports its computed numbers: ratio,
Ackermann %, joint angles, plunge, stroke, spring travel and screw depth.

**Three facts about SolidCraft shape the plan:**

1. **A plugin holds at most 32 commands and a 64 KiB `plugin.json`.** OmiGears already uses 20 and
   51.9 KB. The vehicle parts therefore go in **a second plugin, built from the same repository and
   code** (decision D1).
2. **Main can make all of these mechanisms move.** It has ball, slider, cylindrical and pin-slot
   joints with travel limits, gear, rack, screw and cam links, and closed loops. It also has
   interference checks over a motion.
3. **Main's new form tools** (sections, icon buttons, live hints, pictures) and **print faces**
   make forms simpler and exports correctly oriented.

**Order of work** (section 9):

0. Foundations, and OmiGears moved to main.
1. Wheels.
2. Driveline.
3. Differentials, gearboxes and axles.
4. Corners.
5. Tracks.
6. Power and chassis.
7. The Vehicle workspace and the rolling chassis.
8. Other vehicles (later).

Each phase is usable and releasable on its own.

---

## 2. Decisions for you

The plan assumes each recommendation unless you say otherwise.

| # | Decision | Recommendation | Alternatives |
|---|---|---|---|
| D1 | One plugin or two | **Two plugins, one repository, one shared core.** OmiGears keeps the gears; the new plugin has the vehicle parts and the print tools. | One plugin: impossible within 32 commands and 64 KiB (section 3.2). Three or more plugins: more installs, and a workspace can only show its own plugin's commands. |
| D2 | The new plugin's name | **OmiRC** | OmiMech, OmiVehicles, OmiParts |
| D3 | Bought hardware as 3D models | **Seats and pockets only.** Each reply lists the hardware to buy; phase 7 adds a Hardware panel that totals it. | Ask for the `file` permission so the plugin can insert SolidCraft's library bearings and screws. Or ask SolidCraft to let plugins insert library parts without `file`. |
| D4 | Where the printer numbers live | **As design parameters** (`print_hole_comp` and the others). Both plugins read them, they show in SolidCraft's Parameters list, and they are saved with the design. Each plugin remembers your last profile to seed new designs. | Per-plugin user storage only, which means calibrating twice. |
| D5 | Steel or printed by default | **Steel first** for cross pins, hinge pins, shafts after the main reduction, pivot balls, springs and contacts. Printed versions are options. | Fully printed by default, which the failure record argues against. |
| D6 | Support-free everywhere | **Yes, enforced by tests.** Some parts will look different from moulded RC parts: teardrop holes, chamfers instead of fillets underneath, and split housings. | Allow supports for a few hard parts. |
| D7 | Vehicle workspace and panels | **Yes, in phase 7**: a Vehicle workspace with Parts, Hardware, Print check and Gearing panels | Ribbon buttons and forms only |
| D8 | Releases | **One release per phase.** Each release targets the SolidCraft release that first contains the main-branch features it uses. | One big release at the end |

---

## 3. What SolidCraft main gives us

### 3.1 Features we will use

| SolidCraft (main) | Use in the plan |
|---|---|
| The entry deadline counts only plugin code, not modelling (0.51.0; checked here: a 50:50 bevel pair took 48 s as an ordinary command) | Time no longer forces long jobs. Only assemblies that need more than 256 host calls do: the rolling chassis, and long tracks with a joint per link. OmiGears' herringbone, bevel, hypoid and worm get a preview again. Caps that existed only for the old 30 s limit go. |
| `plugin.preview` tells an entry it is only previewing | Previews leave out detail: hardware seats, tread lugs, mould halves, joints. |
| A failed preview shows its error above the fields | Refusals are one short sentence that says what to change. |
| Form layout: collapsible sections, choices as icon buttons, toggle-button lists, help links, option pictures up to 1024 px | Forms have the sections *Type · Size · Interfaces · Fit · Motion · Printing*. The part type is picked with icon buttons; pictures explain caster, offset and plunge. Long help moves to help links, which saves manifest space. |
| Live computed hints (`dialog@0.1`) | Shows values as you type: ratio, pitch diameter, centre distance, top speed, Ackermann %, pack voltage, link count. Offers only the bearings that fit a shaft and only a brand's servo splines. |
| Joints: rigid, revolute, slider, cylindrical, pin-slot, **ball**, with `limits`. Links: gear, rack, screw, cam, `motion_link`. Closed loops. `joint.as_built` takes any joint type. | Wishbone corners and steering linkages move on true ball joints. Shocks compress within their travel. Dogbones plunge (pin-slot). Universal joints show their speed ripple. Differentials split speed. |
| `motion.interference`, contact sets | Tests drive every mechanism through its travel and check for collisions; steering stops. |
| Shaft Spline, `shaft_spline.insert` (involute, straight-sided, serration; editable) | Splined shafts and bores. Slip shafts with a master tooth, so they fit only in phase. |
| `body.print_face` | Every part marks the face it prints on, so STL/3MF export and *Send to slicer* lay it down correctly. |
| `model.faces` and `model.edges` (area, centre, plane normal, cylinder axis and radius) | The print check's analysis |
| `inspect.draft` | A visual overhang overlay from the print check |
| `parameters.add`, `parameters.change` and `parameters.list` | The shared printer profile (D4) |
| `user-storage@0.1` | Your last profile and preferred hardware |
| Docked panels and plugin workspaces (`ui@0.1`) | The Vehicle workspace (phase 7) |
| Selection fields | Fit a part to picked geometry: a bracket on a face, a bearing seat in a hole, a servo mount around a servo model from the *servo-assets* plugin. |
| Standard parts library, `parts.insert` (bearings, screws, nuts, washers, set screws, dowel pins). **Needs `file`.** | Optional (D3) |
| Nightly builds of main | The test host |

### 3.2 Limits we design around

| Limit | Consequence |
|---|---|
| 32 commands per plugin | OmiGears 20 (+0). OmiRC: 26, with room for 5 more. |
| 64 KiB `plugin.json` | OmiGears 51.9 KB. OmiRC uses these levers: shared field definitions, short titles, help links and pictures instead of long descriptions, and presets instead of extra fields. The build fails above 60 KiB. If the parts still don't fit, OmiRC splits into a driveline plugin and a chassis plugin. Asking SolidCraft for a larger cap is worth trying, since it recently raised other plugin limits. |
| 256 host calls per run, unless the user raises it | A part takes about 20 to 200 calls. Repeats are placements of one component, not new bodies. The rolling chassis runs as a long job (about a million calls, 10 minutes). |
| Plugins can't read each other's storage or settings | Hence design parameters for the shared profile (D4) |
| Design storage is read 1 MiB per call | Edit records (about 2 KB per part) are read in pieces in big designs. |

---

## 4. Architecture and rules

### 4.1 One repository, two plugins

```
crates/omicore     involute, bevel, worm, cycloid, spline and sprocket geometry; components,
                    placements and joints; forms → manifest; edit records; sketches; print
                    rules; hardware tables; print-check analysis; mechanism solvers
plugins/omigears    gear commands (today's src/entries); package/omigears
plugins/omirc       vehicle commands and print tools; package/omirc
host-check/         sandbox-limit checks for both packages
plugin-tests/       SolidCraft host tests, one folder per plugin
```

Gear geometry lives in the core, so OmiRC's differentials, gearboxes, portals and sprockets use
the same code as OmiGears. `build.sh` builds, tests and zips both packages and checks both manifest
sizes.

### 4.2 Rules every generator follows

1. **Components and joints.**
   - Each part is a component built about its own origin, then placed. Copies are placements
     of one component, for example four wheels or a hundred track links.
   - Joints are made when the parts go into the design itself, as OmiGears does now.
2. **Print orientation is designed in.**
   - The print face is marked with `body.print_face`.
   - The reply names the face, the material class, and walls and infill.
   - Orientation follows load first: arms lie flat, shafts lie along their axis, gears and
     rims stand on their face.
3. **Support-free by construction** (section 5). A part that cannot print in one piece is split,
   with alignment pins or screws.
4. **Fits come from the printer profile**, never from fixed numbers (section 4.4).
5. **Standard interfaces** (section 4.3), so parts made separately fit together with their
   defaults.
6. **Steel first** (D5).
   - Each part knows which of its elements are bought (pins, shafts, balls, bearings, springs,
     contacts) and which are printed.
   - You can move that line, for example a printed shaft instead of steel stock. The torsion,
     fit and orientation checks then re-run.
7. **Bought hardware is listed** with exact sizes, such as "4 × bearing 5x11x4, 2 × M3x12 socket
   head, 1 × steel pin Ø2x10", and seats are sized for it.
8. **Computed performance.** Every generator reports the numbers that matter for its mechanism
   and flags any that break a rule, for example:
   - Ackermann error against the target
   - U-joint angle equality and phase
   - half-shaft plunge at droop and bump
   - shock stroke against wheel travel
   - motor screw depth against the motor drawing
   - contact spring travel against the cell's length spread
9. **Editable.** *Edit part* reopens the form with the part's inputs, by generalising today's
   Edit gear. Fixes proposed by the print check are edits to those inputs.
10. **A light preview path** using `plugin.preview`.
11. **Original geometry.** Designs are built from rules and standard dimensions. Nothing is copied
    from other projects; several of them are non-commercial, and Tweaker-3 is GPL.

### 4.3 Standard interfaces (shared tables in the core)

| Interface | Contents |
|---|---|
| Screws M2–M5 | ISO 273 clearance holes, self-tapping pilots (about 0.8 D), heat-set insert holes (M3 printed: 4.2 mm, depth L + 1), nut traps (M3: 5.7 AF × 2.7), nylock traps (M3: 4.3 deep), counterbores (M3: Ø6.5 × 3.5), 90° countersinks. Each comes with its sacrificial bridge layer. Screwing straight into plastic is rated at about 1 N·m for M3, so serviced joints get a nut, a nylock or an insert. |
| Bores | Round, D, double D, hexagon, square (as a diamond when lying down), keyway (DIN 6885), spline (native), cross pin (at most 0.3–0.4 × shaft Ø) |
| Shafts | RC motor shafts 3.175 and 5 mm. Gearmotor D-shafts: N20 3 mm (2.5 across the flat), 25D 4 mm (3.5), 37D 6 mm (5.4). TT double-D 5.4 (3.7). Robotics ½" hex (rounded to 13.75 mm). DIN 471 grooves and DIN 6799 E-clips on steel only. |
| Wheel hexes | 7 mm (1/24, 4 mm bore, 3 mm thick); 12 mm with 2 × 10 mm pin, 5 mm axle and M4 nut (1/10); 14 mm; 17 mm with M12 × 1.0 or M12 × 1.5 nut (1/8); 24 mm |
| Bearings | MR63, 683, MR74, MR85, MR105, MR115, MR128, 623, 624, 684, 686, 688, 608, 6700, 6701, 6800, 6802, 6900. Shielded widths are stored separately, and flanged versions are included. |
| Ball joints and links | Pivot balls 4.8 / 5.8 / 6.8 mm on M3; M3 left/right turnbuckles; M3/M4 rod ends; hinge pins 3 mm (1/10, unverified) and 4 mm (1/8) |
| Servos | Micro (SG90-class: body 22.2 × 11.8, 32.2 over the ears, ears 16 mm above the base, holes 27.9 apart); standard (holes 49.5 × 10, 40.7 between bracket walls); Hitec spline diameters (15T 4.0, micro 25T 5.0, 24T 5.76, 25T 6.0, large 15T 8.0); brands' tooth counts (Futaba 25T, Hitec 24T, JR/KO/Airtronics 23T) |
| Motors | Mabuchi 130 to 775 faces (for example RS-540: 2 × M3 at 25.0, boss Ø13 × 4.5, at most 5 mm screw depth); N20 (2 × M1.6 at 9.0, or 7.7 on clones); Pololu 25D (2 × M3 at 17.0, ≤ 6 deep); 37D (6 × M3 on Ø31, ≤ 3 deep, shaft offset 7 mm); TT gearmotor; brushless 25 / 16-19 / 25.4 mm; outrunner crosses 16 × 19, 25 and 39.6 mm square |
| Cells and packs | AA, AAA, C, D, 9V, 14500, 16340/CR123A, 18650 (flat, button and protected), 21700, CR2032, each with its maximum and minimum envelope; LiPo 2S standard (139 × 47 × 25.1), shorty (93–97 × 47 × 25), low profile (139 × 47 × 18.5); NiMH stick (about 140 × 48 × 25) |
| Gear pitch | Module, or diametral pitch: 32P (m 0.794), 48P (m 0.529), 64P (m 0.397). Tamiya module 0.6 (about 42.3P) meshes with none of them. |

### 4.4 The printer profile

A *Printer* command sets the profile, and every form takes its defaults from it.

| Field | Default | Meaning |
|---|---|---|
| Nozzle, layer height | 0.4, 0.2 mm | The line width is taken as about 1.1 × the nozzle (0.45 mm). |
| Hole compensation | 0.2 mm (range 0–0.3) | Printed holes come out about 0.1–0.3 mm undersize. Set 0 if the slicer compensates. |
| Fit classes, on top of hole compensation | Press −0.10–0, with a 0.5 × 45° lead-in · Snug +0.10–0.20 · Sliding +0.30–0.40 · Loose +0.50–0.60 | Bearings and dowels · hex pockets and bosses · telescoping shafts and turning pins · clearance only |
| Print-in-place gap | 0.30 mm per side (PLA), 0.35–0.40 (PETG); at least 2 layers in Z | Held in absolute millimetres at every size |
| Gear backlash | 0.1 mm | As OmiGears today |
| Overhang limit | Derived (about 48°), or a set 45°, 60° or 75° | Measured from vertical |
| Longest bridge | 5 mm (10 mm for a tuned printer) | A longer flat span gets a roof or ribs. |
| Elephant foot | 0.2 mm | Bed edges get a 0.4–0.6 mm 45° chamfer, and holes opening onto the bed 0.3–0.5 mm. |
| Material | PETG | Each material carries its own clearance preset, its heat limit and its parts. |

**Derived from the nozzle and the layer height**, unless you set them yourself. The overhang rule
is Hubs' "each layer rests on 50% of the one below", applied to the line width and layer height.

| Derived value | Rule | 0.4 nozzle, 0.2 layers | 0.6 nozzle, 0.3 layers |
|---|---|---|---|
| Thinnest wall | 2 line widths. Prusa calls walls between 1 and 2 perimeters unprintable. | 0.9 mm | 1.35 mm |
| Thinnest feature (tip land, tread rib, letter stroke) | 1 line width | 0.45 mm | 0.66 mm |
| Smallest practical module | Tooth thickness πm/2 holds about 4 lines at module 1 | About 1 (0.8 with a check) | About 1.5 |
| Flexures, snap lips, TPU walls | Whole numbers of lines | 0.45 / 0.9 / 1.35 mm | 0.66 / 1.32 mm |
| Overhang limit | arctan(0.5 · line width / layer height), kept between 35° and 75° | About 48° | About 48° |
| Sacrificial bridge layer | Exactly 1 layer, 2 over large openings | 0.2 mm | 0.3 mm |
| Thin horizontal parts (flanges, floors, beadlock rings) | Rounded to whole layers | Multiples of 0.2 | Multiples of 0.3 |
| Vertical print-in-place gap | At least 2 layers | 0.4 mm | 0.6 mm |
| Horizontal print-in-place gap | About 0.75 × nozzle, at least 0.3 mm | 0.3 mm | 0.45 mm |
| Curved 3D surfaces (bevel teeth, worm threads, domes) | Warn above about 0.16 mm layers | Warns | Warns |

**Material presets:**

| Parts | Material | Heat limit |
|---|---|---|
| Tires, bumpers, seals, spiders | TPU 95A | n/a |
| Chassis, trays, brackets, servo mounts | PETG (ASA outdoors) | About 70 °C |
| Arms, links, knuckles, towers, motor mounts | PA / PA-CF, or PETG as the fallback | About 145 °C for PA |
| Gears, diff cases, hubs | PA, PC or PETG | |
| Prototypes and coupons | PLA | About 57 °C, so never in the drivetrain or near the motor (motors run up to 77 °C) |

**Calibration coupons.** The *Printer* command prints them; you read off what printed well and
enter it.
- **Press-fit ladder** in 0.05 mm steps.
- **Hole ladder.**
- **Overhang fan:** 35° to 75°.
- **Bridge ladder:** 5 to 20 mm.
- **Hinge-gap card:** print-in-place gaps.
- **Gear-module ladder:** module 0.6 to 1.25 pairs.
- **Torsion bar** (optional), for printed shafts.

The profile is stored as design parameters (`print_*`), so both plugins read the same numbers.

---

## 5. Printing without supports

### 5.1 Rules each generator applies

| Situation | Rule |
|---|---|
| Downward faces | Never steeper than the overhang limit |
| Horizontal holes | Truncated teardrops: the flat at height R is 2R·tan 22.5° ≈ 0.83R wide, 2.1 mm for a 5 mm hole. Stretched by half a layer so slicing steps don't intrude. Holes under about 3 mm stay round. Never a press fit. |
| Profile bores lying down | D or double D with the flat on top (a short bridge). Hex with a flat on top: its top bridge, 0.577 × across flats, stays under 5 mm up to 8.7 mm across flats. Square as a 45° diamond. |
| Holes and pockets over air (counterbores, nut traps facing the bed, a seat stepping down to a through-hole) | The two-layer hanging-hole bridge: one layer of two bridges leaving a slot, one crossing layer closing it to a square, then the hole continues as an octagon |
| Flat ceilings | Only anchored on two opposite sides and within the bridge limit. Otherwise a pointed 45° roof, ribs or a split. |
| Bottom edges | 45° chamfers, never fillets. Fillets only on top and vertical edges. |
| Bosses and ribs under a face | 45° cones and gussets |
| Balls and sockets | A ball on a flat with a 45° cone; sockets as split or fingered cups |
| Arches and domes | Pointed, with sides at most 45° from vertical |
| Text and markings | On top or vertical faces only |
| No good orientation | Split, with pins or screws (diff cases on the cross-pin plane; gearbox housings and axle housings on their shaft plane; shock caps) |
| Strength against support-freedom | Keep load in the layer plane first, then remove overhangs by geometry, then split, and only then accept a weaker orientation. |

### 5.2 The print check

A read-only command. Its inputs:
- the bodies to check (default: all visible);
- the build direction: as marked, the current Z, or *find the best*;
- the limits, taken from the printer profile.

It states its convention, angles from vertical, and converts Prusa, Orca and Cura settings.

| Pass | Method |
|---|---|
| Face pass | `model.faces` on each body. Flag faces with n_z < −sin(limit) that are not at bed level. Severity = area × (−n_z − sin limit). |
| Classification | Flat downward faces are bridges when they are anchored on two opposite sides (found from `model.edges` and the neighbouring faces) and within the limit. Otherwise they are long bridges, or islands, which are always errors. Horizontal-axis cylinders over about 1.5 mm radius are holes or bosses lying down. Downward fillets are flagged. |
| Slice pass | Sections at layer steps. Each layer minus the previous layer grown by h·tan(limit) leaves a short anchored bridge or unsupported material. This catches what face normals miss. |
| Minimum features | Errors: walls under 1 line, and print-in-place gaps under 0.3 mm in XY or 2 layers in Z. Warnings: walls of 1–2 lines, features under 0.1 mm, and horizontal pins under 5 mm in diameter. |
| Orientation search (optional) | Candidates: the normals of the ten largest face clusters, the main axes, and the convex hull. Cost: overhang over (bed contact + contour), re-implementing Tweaker-3's published idea, not its GPL code. Plus a **strength term**: a part declares its load axis, so the search never "fixes" a wishbone by standing it up. |

**The report.** For each part it says either *prints without support* or lists the problems. Each
problem gives:
- what it is;
- where it is (a point, and a box to highlight);
- the measured value against the limit, for example "62° from vertical, limit 48°" or "span 8.4 mm,
  limit 5 mm";
- its area and severity;
- a ranked list of fixes.

For parts made by OmiGears or OmiRC, the fixes are **input edits**, for example:
- "make the bore a truncated teardrop";
- "add two bridge layers above the counterbore";
- "rotate 90° about X (cost 0.8 → 0.2)";
- "split at z = 12 mm with 2 × Ø3 pins";
- "raise the wall to 0.9 mm".

One button applies a fix and runs the check again. For other bodies the fixes are advice. Options
set the print face to the best orientation and show the draft-analysis overlay.

The same check runs in the tests over everything both plugins make (section 8).

### 5.3 Layer lines

A printed part is a stack of welded layers. Along a layer it is nearly as strong as the plastic;
across the layers only the welds hold it. Every printed body therefore says how its layers run
against its main loads. The audit is in [audits/layer-lines.md](audits/layer-lines.md).

**Which way is strong.** "Lying" means the load's axis lies within 30° of the layer plane.
"Standing" means it is within 30° of upright. Anything between is judged by its worse case.

| Load | Strong | Weak | Why |
|---|---|---|---|
| Pull (a link, a shank, an eye) | lying | standing | a pull across the layers opens one weld |
| Bending of a slender feature (an ear, a post, a tooth, a jaw) | lying | standing | the tension side of the bend is across the layers |
| Torsion (a shaft, a spring's wire) | lying | standing | the shear runs round each weld and peels it |
| Hoop (a bore pushed open, a cup round a ball) | standing (the ring in whole lines) | lying (the ring cut by layers, split at its sides) | |
| Compression | either | — | it squeezes the welds shut |
| Snap-fit flex (a finger, a lip) | lying | standing | each flex opens the root's weld; cantilevers built along Z are rated poor (Klahn 2016) |
| Thread pull-out (a screw in a pilot) | standing (the thread across the layers) | lying (the thread along them) | lying, a pull tears the layers above and below the thread |
| A press fit bursting a boss | standing | lying | it is a hoop load |

**How much weaker.** These are the shares of the strength along the layers that a part keeps across
them. They are omicore's `grain::across`, and the reply quotes them.

| Material | Share | Source |
|---|---|---|
| PLA | 0.55 | CNC Kitchen, standing hooks (bending, the way RC parts break) |
| PETG | 0.46 | CNC Kitchen, standing hooks |
| ASA | 0.29 | CNC Kitchen, standing hooks, no enclosure |
| ABS | 0.29 | taken as ASA's near twin |
| PA-CF | 0.51 | Bambu Lab PAHT-CF datasheet, bending Z/XY (tensile 0.73) |
| PA, PC | 0.5 | assumed: no common-rig test found |
| TPU | — | its layers bond about as well as its lines: not derated, and no load in it is weak |

Treat the numbers as a middle, not a bound:
- Datasheets print their Z bars hot and slow, so their ratios are best cases. Examples are Bambu's
  PLA at 0.90 in tension and 0.89 in bending, and ABS at 0.78 and 0.66.
- Prusa's interlayer adhesion tests give PETG 0.38 and PC Blend 0.33.
- Duty et al. (ORNL, 2019) list ABS at 0.21–0.53 and PLA losing 33–57%.
- Impact across the layers is far worse: 0.19 for ABS and 0.23 for PAHT-CF.
- Fatigue is worse still. In ABS, upright bars lasted 39 cycles against 1592 on edge.
- Thick layers and a cold fan lower the share. Going from 0.06 to 0.4 mm layers cost 74%
  (Kuznetsov 2018). The cooling fan alone changed strength up to 4× (Lee & Liu).

**What to do, best first.**
1. **Turn the part** so that the load runs along the layers. Do this within what 5.1 allows: a
   wishbone lies flat, and a shaft lies down.
2. **Split it** so that each half prints lying down, for example a tower on its side with its foot
   separate.
3. **Put steel through the layers**: a screw, a pin, a shaft or a threaded rod down the weak
   direction. A screw that clamps the layers together also works.
4. **Thicken and fillet the root.** Use a fillet or a 45° gusset (which prints without support), or
   three lines of wall round a bore lying in the layers.
5. **Say the limit in the reply**, when nothing else fits.

**What the code does.**
- **Declared grain.** In omicore, each entry declares per printed body its main loads, each with an
  axis in the body's own frame (`Run::layers`, `grain::Grain`). A pure function judges each load
  strong, mitigated or weak against `up`, and gives a reason.
- **The reply.** Its `layer_lines` key gives the lines per body. A weak load that nothing mitigates is
  also a line in `warnings`.
- **The sweep test.** A unit test per plugin runs its defaults and its host cases. It fails on a
  printed body with no declaration, and on a weak load that is not on the plugin's accepted list
  with its reason.
- **The neck check.** OmiPrint's print check needs no declarations. It slices each body as it
  stands and reports its weakest neck: the section that takes the least push at the top of what
  stands over it. It gives the neck's area, thickness, the height it carries, and a rough breaking
  push and pull in the profile's material. A neck is a warning when what stands over it is at
  least 8 times its thickness and 12 mm or taller. What stands over a section follows the island
  above it even as it leans, and stops where it merges with another island. Split's pieces are not
  judged.

---

## 6. The commands

Every OmiRC form has the same sections:
- **Type** (icon buttons)
- **Size** (with class presets)
- **Interfaces** (bores, hexes, screws, bearings)
- **Fit** (from the profile)
- **Motion** (joints on or off)
- **Printing** (material, orientation override)
- **Hardware** (steel or printed)

The defaults below are for 1/10 scale unless stated.

### 6.1 OmiGears (20 commands, no new ones)

| Change | Detail |
|---|---|
| Main-branch forms | Sections (Gear · Mate · Bore and hub · Fit · Motion), icon buttons (hand, plane, bore shape), help links, live hints (pitch diameter, centre distance, ratio, contact ratio, undercut) |
| Pitch system | Module or diametral pitch (32P, 48P, 64P), plus Tamiya module 0.6 |
| Previews | Herringbone, bevel, hypoid and worm become ordinary commands with a preview. `plugin.preview` leaves out joints and small details. |
| Caps | Remove the caps that came from the old 30 s limit, starting with the pulley's 150 teeth. |
| Print faces, fits, materials | Each part marks its print face. The *3D printing* fit takes its numbers from the printer profile. Replies carry material and orientation. |
| Hubs | Set screws with a nut trap and a teardrop hole (left over from 0.50.3). Bed-edge chamfers. Optional lightening holes with 45° tops. |
| Steel output shafts | Gearbox output shafts printed upright are weak in torsion, so steel D or hex inserts become the default, with printed shafts as an option. |
| Support-free audit | Each gear type is run through the print check and fixed where it fails (below). |

| Part | Likely problem | Planned fix if the check confirms it |
|---|---|---|
| Worm, printed upright | Thread flanks at 20° pressure angle face down at about 70° from vertical | A 25–30° pressure angle for printed worms, or print the worm lying down on a flat cut along its axis, in two halves with pins |
| Worm wheel | The upper half of the throat faces down | Limit the throat arc to the overhang limit, or add a 45° chamfer above it |
| Bevel and hypoid | The heel region near the back cone | Already printed on the flat back face; the check confirms it |
| Crowned spur gears | Slight undercut from the crowning | The check measures it; keep the crowning within the limit |
| The rest (spur, helical, herringbone, internal, rack, cycloidal, planetary, pulleys, sprockets, ratchet, Geneva) | Expected to pass already | Confirmed by the check in tests |

### 6.2 OmiRC (26 commands)

| Family | Commands |
|---|---|
| Wheels | `rim` · `tire` · `hub` |
| Driveline | `shaft` · `ujoint` · `coupling` · `bearing` |
| Diffs, gearboxes and axles | `differential` · `gearbox` · `axle` |
| Corners | `balljoint` · `arm` · `knuckle` · `shock` · `steering` · `suspension` |
| Tracks | `track` |
| Power and chassis | `battery` · `motor-mount` · `servo-mount` · `bracket` · `chassis` |
| Tools | `print-check` · `printer` · `edit` · `vehicle` |

#### Wheels

**`rim`: wheel rim**
- **Types:**
  - presets: 1/10 touring (52 × 26), 1.9" crawler, 2.2" buggy, 2.2"/3.0" short course, 2.8", 3.8"
    truck (17 mm hex), 1/8 buggy (17 mm hex), 1/24 micro (7 mm hex);
  - custom.
- **Inputs:**
  - bead seat diameter = nominal × 25.4 (±1 mm);
  - width and offset (zero puts the hub face at the rim's centre; positive is behind it);
  - barrel wall 1.0–1.75 mm;
  - lip height × thickness 2.0–2.3 × 1–2 mm;
  - bead channel: 4 mm on 1.9", 5.5–5.9 mm on 2.2";
  - inner ridge;
  - 4 × Ø2 mm vents;
  - spokes: count, style, duty;
  - hub: hex 12.2–12.3 across flats, 4–4.7 deep, axle hole 4.2, Ø14 nut counterbore;
  - beadlock: M2 screws, 5–24 per ring, with nuts or inserts in printed rings.
- **Motion:** turns on its hub.
- **Prints:**
  - face down with the axle vertical, so bead circles are round and the channel needs nothing;
  - spokes within the limit;
  - lips sized so they survive mounting a tire (OpenRC F1 rims snapped there).
- **Checks:** bead diameter against the class; the tire fit.

**`tire`: tire, insert or mould**
- **Types:** TPU tire · TPU insert (foam replacement) · mould (2-piece, 3-piece with a core or the
  rim, or radial segments).
- **Tire inputs:**
  - bead taken from the rim: bead ID = rim bead OD − 0–0.5, bead width = channel − 0.2;
  - outside diameter and width;
  - a solid tread layer of 1–1.5 mm;
  - core infill guidance, 4–20%;
  - lugs: pin, block, chevron, rib or spike, with size, count, stagger and height;
  - Shore 85A or 95A;
  - retention by snap lip or beadlock, because TPU grows with heat and slips.
- **Insert:** 1 wall, 3.5–6% gyroid.
- **Mould inputs** (*proposal*, since no source gave numbers):
  - wall and alignment cones;
  - M3 bolt bosses with nut traps;
  - one or two fill holes of 5–8 mm at the lowest point;
  - vents of 1.5–2.5 mm at the lugs' high points;
  - an overflow reservoir;
  - 1–2° of draft on lug walls;
  - rim keying: holes, ribs or dovetails;
  - a note on materials: urethane needs release every pour (ReoFlex 30 at 30A, VytaFlex 60 at 60A
    for carpet); platinum silicone needs XTC-3D then Ease Release 200, and is inhibited by
    uncured resin.
- **Prints:**
  - TPU tire with the axis vertical;
  - mould halves split face down, with fill and vent channels at 45°.
- **Checks:** tire diameter against the class; mould draft; the cast part releasing from each
  piece.

**`hub`: hubs and adapters**
- **Types:**
  - wheel hex: 7 / 12 / 14 / 17 / 24 mm, with a cross-pin slot at least the pin diameter deep and
    pin + 0.1–0.2 wide, and a nut;
  - set-screw hub on D shafts, with a nut trap and a teardrop screw hole;
  - servo-spline hub: clamps a bought horn by default; a printed spline only with a calibration
    value, because a 24–25T spline under 6 mm is marginal on a 0.4 nozzle;
  - flange hub for robots (bolt circle).
- **Inputs:** hex across flats, thickness (6 mm on 12 mm hexes; it sets the wheel offset), axle,
  pin, and nut thread.
- **Prints:** flat, with the axis vertical.
- **Buy:** pin, nut, set screw.

#### Driveline

**`shaft`: shafts and telescoping shafts**
- **Types:** plain shaft · stepped shaft · telescoping or slip pair.
- **Inputs:**
  - length;
  - segments, each with a profile (round, D, double D, hex, square, keyed DIN 6885, spline via
    `shaft_spline.insert`) and a size;
  - shoulders, cross holes, flats, chamfers and threaded ends;
  - DIN 471 / 6799 grooves, sized automatically on steel only.
- **Material:**
  - **Steel stock** (default): a reference body for the assembly, plus the cut length in the
    hardware list.
  - **Printed:** a torsion check, τ = 16T/(πd³). The printed allowable is 15–25 MPa (*proposal*;
    no test data), which about doubles the diameter of a steel shaft.
- **Telescoping inputs:**
  - an overlap of at least 1.5–2 × the width across flats at full extension;
  - travel = the suspension's length change + 20%;
  - radial clearance 0.15–0.25 mm;
  - a profile that fits only in phase (double D, or a spline with a master tooth) by default.
- **Motion:** slider joint with travel limits for telescoping pairs.
- **Prints:** lying along the axis on a D-flat, so the layers run along the shaft.
- **Checks:** torsion; engagement at full extension; phasing.

**`ujoint`: universal joints**
- **Types:** single · double (DCJ, with a centre yoke) · with a slip yoke.
- **Inputs (DIN 808 proportions as defaults):**
  - outside diameter ≈ 2 × bore;
  - single length ≈ 2.1 × outside diameter;
  - cross spacing of a double joint ≈ 1.1–1.4 × outside diameter;
  - the bore profile at each end;
  - cross pin diameter and pin type: dowel, M2/M3 screw shank, threaded pin, or print-in-place
    (0.3 mm gap);
  - ear thickness and gap.
- **Motion:**
  - yoke, cross and yoke on revolute joints in a closed loop, so driving the input shows the real
    output ripple, ω₂ = ω₁ cos β / (1 − sin²β cos²γ₁);
  - double joints phased correctly.
- **Prints:**
  - yokes lying down with the pin axis vertical, so the ears are continuous perimeters and the pin
    holes are round;
  - shaft bores as D or double D with the flat up, or teardrops;
  - the cross flat, with steel pins.
- **Checks:**
  - the maximum angle from geometry (an ear tip against the other hub);
  - for a double joint, both angles equal within 1° and the yokes in phase;
  - Spicer's advisory, β_max ≈ 31.6/ω, for fast, heavy shafts.

**`coupling`: dogbones, CVDs and couplings**
- **Types:** dogbone with outdrive cup · CVD (a pin through a ball end) · rigid clamp · jaw with a
  TPU spider · Oldham · drive dog.
- **Inputs:**
  - bone and ball or barrel diameter; steel pin 2–2.5 mm;
  - cup inside diameter, slot width and length (which set the plunge), depth and mouth chamfer;
  - for couplings, two independent bores in any of the profiles;
  - the plunge and angle needed, taken from the suspension.
- **Motion:** pin-slot joints for plunging pins, revolutes for CVD pins, two sliders for an Oldham
  coupling.
- **Prints:** cups and jaws with the axis vertical, so slot walls are perimeters, with a large
  fillet at the slot root; spiders flat in TPU.
- **Checks:**
  - the bone stays engaged at full droop;
  - the pins don't bottom at full bump;
  - the angle limit, tan β ≈ (mouth radius − bone/2) / depth.

**`bearing`: bearing housings**
- **Types:** pillow block (slotted M3/M4) · flange with 2, 3 or 4 bolts · insert or carrier for a
  case · axle-tube end cap · airsoft-BB bearing (6 mm balls, which actually measure 5.94–5.95) ·
  plain bushing (slow pivots only).
- **Inputs:**
  - a bearing from the catalogue;
  - pocket = OD + hole compensation − 0.05–0.10 interference per side;
  - a 0.3–0.5 mm lead-in;
  - a backing lip at OD − 1–1.5 (MR sizes) or OD − 2–3 (62x, 68x, 608), *proposal*;
  - retention by lip plus cap, snap ring or clip;
  - crush ribs as an option.
- **Prints:** pocket axis vertical; a hanging-hole bridge where the pocket steps down to a
  through-hole.
- **Buy:** the bearing.

#### Differentials, gearboxes and axles

**`differential`**
- **Types:**
  - open bevel; spool (locked); locker (a sliding dog collar);
  - spur-gear differential (*proposal*, built with the planetary code; every tooth prints flat);
  - sealed for oil (O-ring grooves, gasket land).
- **Input gear:**
  - **bevel ring at the side** (left or right) with a pinion at 90°, and an optional hypoid offset.
    This is the axle layout; the ring is a separate gear bolted to the case flange, so it can be
    reprinted as a consumable;
  - **spur, helical or herringbone ring at the centre.** This is the gearbox layout: symmetric
    bearing loads, flat case halves, and the ring's teeth upright, their strongest orientation;
  - worm.
- **Inputs:**
  - 2, 3 or 4 spiders, with the **assembly check that 2·z_side / N is a whole number**;
  - spider and side teeth;
  - module at least 1 for printed gears;
  - pressure angle 20–25°;
  - face width;
  - steel cross pin (dowel, M3 shank or 2–3 mm rod), a cross with half pins for 4 spiders;
  - PTFE or brass thrust washers;
  - the case split on the cross-pin plane, with 3–6 M2.5/M3 screws;
  - a bearing at each end of the case;
  - vents;
  - the outdrive: cup for a dogbone or CVD, hex, D or spline.
- **Motion:**
  - the case turns, linked to the ring and pinion;
  - side gears turn relative to the case, linked through the spiders, so holding one wheel turns
    the other twice as fast.
- **Prints:**
  - case halves flat, with the cross pins in half-round grooves in the split face rather than
    horizontal holes;
  - bearing seats vertical;
  - gears on their back faces.
- **Checks:**
  - assembly;
  - tooth thickness against the line width;
  - cone angles;
  - ratio and final drive.
- **Buy:** pins, bearings, washers, screws; optional silicone oil (5,000/5,000/3,000 cSt for 1/10
  4x4 front/centre/rear).

**`gearbox`: RC transmissions**
- **Layouts:** 3-gear laydown or standup · 4-gear · 4WD centre (front and rear outputs) · TT-style
  propshaft · crawler 1- or 2-speed · twin motor · worm.
- **Inputs:**
  - motor shaft 3.175 or 5 mm, with the pinion fixed by a D-bore, set screw and E-clip;
  - pitch (DP or module) and teeth;
  - idlers (an idler changes the direction and the centre distance, not the ratio);
  - slipper: none, single or dual, with spring force and pad radius giving T_slip ≈ n·μ·F·r, and
    steel plates at the pads, because a slipping printed spur melts;
  - the diff inside, or output shafts with outdrives;
  - bearings per shaft;
  - two-speed: a layshaft, a dog collar with 3–6 lugs on a hex or spline, a fork and a servo mount.
- **Housing:** two halves split on the shaft plane, with bearing seats, a motor mount with a mesh
  slot at least m·Δz/2 long, and screws.
- **Motion:** every gear linked; the dog's engaged gear is linked.
- **Checks:**
  - the ratio chain: final drive = spur/pinion × internal ratio;
  - the output direction: a 3-gear box keeps it, a 4-gear box reverses it;
  - the mesh slot covers the pinion range;
  - the top speed hint, from motor kV, voltage, tire diameter and ratio.

**`axle`**
- **Types:**
  - live beam with the diff inside, full-floating by default;
  - portal, with a hub gear drop of z₁/z₂ and an idler;
  - dead beam; stub axle (independent suspension); swing axle.
- **Inputs:**
  - track, tube OD and ID;
  - the diff's inputs, generated inside;
  - portal gears: the centre distance m(z₁+z₂)/2 is roughly the clearance gained, and each portal
    shaft gets two bearings;
  - bearings per station;
  - hex size and thickness, nut thread;
  - link mounts;
  - steering Cs on front axles.
- **Motion:** the wheels' outputs turn with diff action, and the axle body takes the links.
- **Prints:** housing halves split on the axle's axis plane, so the bearing seats print as troughs
  facing up.
- **Checks:** the portal ratio and clearance; the overall ratio (TRX-4 reference: 7.90:1).

#### Corners

**`balljoint`: ball joints, rod ends and links**
- **Types:** pivot ball stud · cup or rod end · turnbuckle link · solid-axle link · camber link.
- **Inputs:**
  - ball 4.8, 5.8, 6.8 mm or custom, on M3;
  - cup: snap-fit PETG/PA with 3–4 slotted fingers and seat D + 0–0.1; or a TPU liner at
    0.05–0.15 under D, with 0.4–0.8 mm of lip interference on a 4.8 mm ball; or print-in-place
    at 0.3 mm;
  - link length, with M3/M4 left- and right-hand threads on steel rod.
- **Motion:** SolidCraft ball joints, with all three rotations. The research assumed only revolutes;
  main has true ball joints.
- **Prints:** cups opening upward; balls on a flat with a 45° cone; printed balls for light links
  only.
- **Checks:** misalignment of each link over the mechanism's travel, against about ±12–17°.

**`arm`: wishbones and trailing arms**
- **Types:** lower A-arm · upper A-arm · trailing arm.
- **Inputs:**
  - inner hinge pin diameter (3 mm at 1/10, 4 mm at 1/8) and boss length;
  - pin-axis yaw and pitch (toe, anti-squat and kick-up, as RC inserts set them);
  - length and width;
  - outer mount: hinge pin or ball stud;
  - 2–4 shock holes, a droop screw boss, a camber-link pickup;
  - boss walls of at least 2–3 perimeters, fillets at the boss roots;
  - bore shape: teardrop or flat roof.
- **Outputs:**
  - instant centre;
  - camber gain ≈ 57.3 / FVSA degrees per mm (FVSA: the front-view swing-arm length);
  - roll-centre height;
  - anti-squat ≈ 100·tan α·L / h_cg (α: the hinge-pin tilt; L: wheelbase; h_cg: CG height).
- **Motion:** turns about its hinge pins.
- **Prints:** flat, so bending stays in the layer plane, in PA or PETG. The hinge bores are the
  known weak spot (the load pushes the pin into a bridged roof), hence thick bosses.

**`knuckle`: knuckles, C-hubs and uprights**
- **Types:** C-hub with steering block (buggy) · ball-joint upright · crawler C and knuckle · rear
  hub carrier.
- **Inputs:**
  - kingpin points, from which caster and KPI follow;
  - stub: a steel stub, or driven with a bearing pair from the catalogue;
  - steering arm length, angle and stud height (from `steering`);
  - a stop screw.
- **Outputs:**
  - trail ≈ r·tan(caster) − e (e: the hub's offset ahead of the kingpin);
  - scrub radius;
  - steered camber. At high RC caster this dominates: 25° caster gives about 12° of camber at 30°
    of steer.
- **Motion:** turns about the kingpin axis, or on ball joints for uprights.
- **Prints:**
  - flat, with the bearing axis vertical and a steel stub;
  - kingpin holes as teardrops;
  - 45° transitions at the steering-arm root;
  - walls of at least 2–3 mm round an 11 mm bearing.

**`steering`**
- **Mechanisms:** direct servo with two tie rods · bellcrank pair with drag link and servo saver ·
  rack and pinion (OmiGears' rack, with travel s = (m·z/2)·θ) · crawler drag link with a tie rod.
- **Inputs:**
  - kingpin distance w and wheelbase L, labelled explicitly, because papers swap them;
  - **target % Ackermann:** 100 ideal, 0 parallel, negative for anti-Ackermann;
  - lock angle;
  - arm length;
  - tie rod in front of or behind the axle;
  - servo throw.
- **Solver:** the arm angle β is solved numerically. The textbook "point the arms at the rear
  axle" rule gives only about 54% (47% with the tie rod in front), and no one linkage matches over
  the whole range. The best fit for 1/10 runs from about 87% near centre to 110% at full lock, so
  the reply shows the curve.
- **Servo saver:**
  - spline: clamp a bought horn, or a printed 23T, 24T or 25T spline with its diameter and a
    calibration value;
  - slip torque between steering torque and the servo's strip torque;
  - a steel spring (outside diameter, rate, preload);
  - cam detent.
- **Motion:** a closed linkage of revolute and ball joints. Driving the servo steers both wheels,
  and the steering stops are the joint limits.
- **Checks:**
  - Ackermann against the target over the range;
  - turning radius (L = 280, w = 190, 30° inner lock: 580 mm at the rear-axle centre);
  - no interference lock to lock;
  - bump steer (the drag link parallel to the panhard bar on solid axles).

**`shock`: shock absorbers**
- **Types:** oil (steel shaft, O-ring or X-ring, printed or bought piston) · spring-only · friction.
- **Inputs:**
  - extended length, with presets: 48 (1/24); 85–92 front and 100–105 rear (1/10 buggy); 90–120
    (1/10 crawler);
  - stroke, default 0.31 × length;
  - bore 12 mm;
  - shaft 3, 3.5 or 4 mm steel;
  - seals, cap (sealed, vented or emulsion), piston holes;
  - a bought spring: inside diameter clearing the body, outside diameter, free length, rate;
  - ends: ball cup or eyelet;
  - mounting points.
- **Outputs:**
  - installation ratio IR ≈ (d/A)·cos θ (d: the shock's distance from the arm pivot; A: the
    wheel's; θ: the shock's angle to the mount point's path);
  - wheel rate = k·IR²;
  - ride frequency f = (1/2π)·√(k/m).
- **Motion:** the body and shaft slide (cylindrical joint with travel limits); the ends are ball or
  revolute joints; an optional coil body shows the spring.
- **Prints:** body and cap with the axis vertical; eyelets as teardrops; the cap held by screws or a
  coarse thread with a 45° runout.
- **Checks:** full bump stays inside the stroke, swept as a slider-crank with the arm.

**`suspension`: whole corners and link sets**
- **Types:** double-wishbone corner (lower arm, camber link or upper arm, knuckle, shock, chassis
  pivot blocks and tower) · trailing-arm rear · solid-axle links: 3-link + Y, 3-link + panhard,
  triangulated 4-link.
- **Inputs:** a class preset or the pickup points. It builds with the commands above, so each part
  stays editable on its own.
- **Outputs:**
  - camber gain, roll centre, anti-squat;
  - for crawlers, anti-squat against the 70–100% (trail) or 110–150% (technical) targets;
  - bump steer.
- **Motion:** the whole corner moves. Tests sweep it from droop to bump and lock to lock.

#### Tracks

**`track`: track systems**
- **Types:** pinned links (optionally with TPU pads) · snap links on 6 mm BBs · continuous TPU
  band.
- **Inputs:**
  - pitch (11 mm default), width, thickness, barrel diameter;
  - pin: 1.75 or 2.85 mm filament, 2 or 3 mm rod, or M3, with tight and loose holes (2.0–2.1 and
    2.3–2.4 mm for a 2 mm pin);
  - guide horns, grousers, dirt windows;
  - sprocket: teeth, pitch diameter p/sin(180°/N), pocket clearance +0.5 mm radial (0.15 mm
    packed with dirt), split halves with 3 × M3;
  - idler, road wheels on 624/686/684 bearings, return rollers;
  - tensioner: a slot and screw, or linked to an arm;
  - centre distance, which sets the link count and sag;
  - TPU band: 0.6–2.25 mm thick, pre-stretched about 5 mm.
- **Motion:**
  - the links are one component placed N times and joined by revolutes;
  - sprockets and wheels turn, and driving the sprocket moves the track. This is a risk to prove
    early, with fewer joints as the fallback (section 10).
- **Prints:** links flat with stepped-teardrop pin holes; sprockets and wheels flat.
- **Checks:** a whole number of links, sag, sprocket engagement.

#### Power and chassis

**`battery`: battery holders and trays**
- **Cells:** AA, AAA, C, D, 9V, 14500, 16340/CR123A, 18650 (flat, button or protected), 21700,
  coin, custom. Pockets are sized from the **maximum** envelope, for example AA Ø14.5 × 50.5.
- **Layout:** cells in series and in parallel; in line, side by side, grid or hex. Side-by-side
  series layouts get a bridging contact at every other end.
- **Contacts** (the parametric part you asked for). Each contact is a plate W × H × T, with an
  optional tab and an optional spring, in a slot of T + 0.1 mm with an exit for the tab or wire.
  Kinds:
  - plate (Keystone-like, about 10.4 × 9.2 × 0.5);
  - coil spring (0.64 mm wire): outside diameter, free length, solid length;
  - plate and spring combined;
  - leaf (0.3 mm spring steel);
  - nickel strip (0.15 × 8) in a slit with a backing wall;
  - M3 screw and nut;
  - pin (brass rod or nail: diameter and length);
  - wire;
  - printed flexure (alkaline and NiMH only).
- **Spring check:** travel ≥ L_max − L_min + preload, which is 1.0 mm for AA, 1.2 for AAA and 1.5
  for C. An 18650 slot taking both flat and protected cells needs 5–6 mm, so it refuses a printed
  flexure.
- **Holder parts:**
  - wall, floor, retention lip;
  - lid: none, slide, snap or screws;
  - wire exit with strain relief;
  - a polarity rim for button-top cells;
  - + and − embossed on top faces;
  - mounting tabs, strap slots;
  - a cell fit coupon.
- **9V:** snap studs 12.45–12.95 mm apart; the smaller stud is positive.
- **Pack frame:** above about 3 A per cell, spring contacts heat up and soften. The holder then
  switches to a pack frame: cells held by their sides, ends open for welded strip or bus bars, an
  insulator cover, a BMS bay.
- **LiPo tray:** presets for 2S standard, shorty, low profile and NiMH stick, with a lead notch and
  strap slots or clip posts. Replies carry the LiPo safety notes: store at 3.80 V per cell, charge
  to at most 4.20 V (4.35 for HV), use a fireproof container.
- **Prints:** open side up; contact slots vertical; snap lips with 45° undersides; wire channels as
  teardrop slots.

**`motor-mount`: DC motor mounts**
- **Presets:**
  - Mabuchi 130, 180, 280, 380, 445, 540/550, 775;
  - N20, with a 9.0 or 7.7 mm pattern;
  - Pololu 25D and 37D, with the 37D's 7 mm shaft offset;
  - TT gearmotor;
  - brushless 540 (25 mm), 2845 (16/19), 42 mm (25.4), outrunner crosses;
  - custom pattern.
- **Styles:** face plate · split clamp, for 130 to 280 cans without face holes · L-bracket.
- **Inputs:**
  - plate thickness, checked against screw length: plate + the motor's maximum engagement ≥ the
    screw, so a 3 mm plate on an RS-540 takes at most M3 × 8;
  - boss relief;
  - mesh slot length m·Δz/2 for the pinion range (3 mm for module 0.6, 15 to 25 teeth);
  - vent clearance;
  - a heat path.
- **Prints:** flat; PETG, ASA or PC near motors (up to 77 °C).

**`servo-mount`: servo mounts and horn adapters**
- **Servo:** classes (micro, mini, standard, low profile), **or a servo model picked in the
  design**, such as one inserted by the servo-assets plugin, sized from its body.
- **Types:** ear mount · clamp · L bracket · box · horn adapter.
- **Inputs:** screws (M2, M2.5, M3 or self-tapping), ear support height, thickness, fillets,
  gussets.
- **Prints:** flat; ear holes vertical.

**`bracket`: brackets and small structure**
- **Types:** L · U/channel · gusset · tube clamp · body post (6 mm) · electronics box (sized from
  the part plus clearance, for example an ESC).
- **Rules** (*proposal*):
  - thickness at least max(3, 1.5 × screw diameter);
  - hole edge distance at least r + 1.35 mm;
  - inside fillet at least max(1, t/2);
  - 45° gussets.
- **Placement:** optionally on a picked face.
- **Prints:** L brackets on their side with teardrop holes, or flat; U brackets opening upward.

**`chassis`: chassis plates and frames**
- **Types:** plate · ladder frame (crawler rails with crossmembers) · tub.
- **Presets** (ROAR 2026 and RTR references):

  | Class | Wheelbase (mm) | Width or track (mm) |
  |---|---|---|
  | 1/10 touring | 250–270 | ≤ 190 |
  | 1/10 buggy | 229–292 | ≤ 250 |
  | 1/10 short course | 320–335 | 273–296 |
  | 1/8 buggy | 270–330 | ≤ 310 |
  | 1/12 | 184–222 | |
  | SCX10-class | 313 | |
  | TRX-4-class | 300–336 | |
  | SCX24-class | 133 | |
  | Mini-Z | 90–102 | |

- **Inputs:** mounting points for the other parts; a bed-size split (for example 180, 220, 250 or
  300 mm) with screwed laps and alignment pins; body posts; a TPU bumper (ROAR: shock-absorbing,
  non-metallic, no wider than the tires).
- **Prints:** flat, in pieces that fit the bed.

#### Tools

**`print-check`**: section 5.2.

**`printer`**: the profile and coupons, section 4.4.

**`edit`**: *Edit part* for every OmiRC part. OmiGears keeps *Edit gear*.

**`vehicle`: rolling chassis**
- **Presets:** 1/10 2WD buggy · 1/10 4WD buggy · 1/10 touring · 1/10 crawler · 1/16 truck · 1/24
  crawler · 1/28 mini · tracked.
- **Builds:** the chassis, corners, steering, drivetrain (motor mount, gearbox, diffs, shafts and
  joints), wheels and tires, a battery tray and a servo mount, all placed and joined. Each is an
  ordinary editable part.
- **Reply:** a parts list, the hardware to buy, a print plan (orientation, material, bed fit) and
  the gearing (final drive, top speed).
- **Runs as** a long job, with progress.

### 6.3 Not in this plan yet (phase 8 candidates)

These are left for a later decision: some could go into OmiGears, which has room for a few small
commands, and some into a third plugin.
- Propellers and jet impellers.
- Rocker-bogie suspension: the bogie pivot midway between its wheels, the body pivot over the
  middle wheel, and a differential bar or bevel differential.
- Aircraft parts: control horns, hinges, firewall mounts.
- Four-bar linkages and cams.
- Lead screws and nuts (Tr8×8).
- Worm winches.
- Cable chains.

---

## 7. The Vehicle workspace (phase 7)

| Element | Contents |
|---|---|
| Ribbon tabs | Wheels · Driveline · Corners · Tracks · Power & chassis · Print |
| Parts panel | Every OmiRC part in the design, with its key numbers. A double click opens *Edit part*. OmiGears parts can't be listed here, because a panel can't read another plugin's records. |
| Hardware panel | The bought parts the design needs, totalled, such as "12 × M3x10 socket head, 8 × bearing 5x11x4" |
| Print check panel | The last check's problems. Buttons select the face or apply the fix. |
| Gearing panel | Motor kV, voltage, pinion and spur, internal ratio and tire diameter, giving top speed, final ratio and rollout |

---

## 8. Testing

- **Unit tests:**
  - geometry: involutes, splines, teardrops and layouts;
  - mechanism solvers: Ackermann against the four-bar solution, the U-joint ripple formula,
    differential speeds, link counts;
  - every check: spring travel, screw depth, plunge.
- **Host tests:** SolidCraft `plugin test` cases for every command and every edit, on a nightly
  build of main, or a local build if a nightly lags.
- **Support-free proof:** every command over a sweep of inputs, and every body must pass the print
  check in its marked orientation.
- **Motion:** every jointed assembly driven through its travel (steering lock to lock, a corner
  from droop to bump, a diff with one wheel held, a track one full turn), with interference at
  hairline level.
- **Sandbox limits:** `host-check` keeps every run under the call, size and manifest limits.
- **Printed reference parts:** a fit coupon, a 12 mm hex hub with a rim and TPU tire, a U-joint, a
  diff, an arm and a knuckle, and a battery holder.

---

## 9. Phases

Each phase ends usable and releasable. Sizes are relative: S, M, L.

| Phase | Contents | Done when | Size |
|---|---|---|---|
| **0. Foundations** | Test host on main (nightly). Repository as a workspace (`omicore`, OmiGears, OmiRC skeleton). Printer profile and coupons. Hardware tables. Support-free geometry kit. **Print check** (all passes, orientation search, fixes for OmiGears inputs). OmiGears on main (section 6.1), including the support-free audit. | OmiGears' 56 host tests and the new print check pass on main. Every OmiGears part passes the print check in its marked orientation. | L |
| **1. Wheels** | `rim`, `tire` (TPU, insert, moulds), `hub` | A printed rim, hub and TPU tire fit a 12 mm hex car. Mould halves assemble and pass the check. | M |
| **2. Driveline** | `shaft`, `ujoint`, `coupling`, `bearing` | A double U-joint with a telescoping shaft runs in phase. A dogbone stays engaged over its travel. | M |
| **3. Diffs, gearboxes, axles** | `differential`, `gearbox`, `axle` | Driving a diff with one side held turns the other side at twice the case speed. A 3-gear and a 4-gear box turn the right way. A portal axle drives its wheels. | L |
| **4. Corners** | `balljoint`, `arm`, `knuckle`, `shock`, `steering`, `suspension` | A 1/10 corner sweeps from droop to bump and lock to lock without collisions. The Ackermann curve matches the solver. Shocks stay within their stroke. | L |
| **5. Tracks** | `track` | A track system drives one full turn. Link count and sag match the formula. | M |
| **6. Power and chassis** | `battery`, `motor-mount`, `servo-mount`, `bracket`, `chassis` | Holders fit real cells with the spring check met. Motor mounts fit real motors. The chassis splits to the bed. | M |
| **7. Vehicle** | Workspace and panels; `vehicle` | A 1/10 buggy and a 1/10 crawler preset build complete, move, and pass the print check. | L |
| **8. Other vehicles** | Section 6.3, by your choice | | |

---

## 10. Risks and open questions

| Risk | Mitigation |
|---|---|
| OmiRC's manifest exceeds 64 KiB | Measure every phase; the budget levers in section 3.2; the planned split into two plugins; ask SolidCraft for a larger cap. |
| Main changes before its release | Test on nightlies; pin `min_host_version` to the release we test on. |
| Heavy geometry is slow or fails in the kernel (tread lugs, mould negatives, spoked rims, bevel diffs) | Placements and sketch patterns for repeats; light previews; long jobs where needed; geometry kept simple where looks don't matter. |
| Big closed loops (a 100-link track, a full vehicle) strain the joint solver | Prove early in phase 0. Fallbacks: joints only on the moving subset, or tracks shown driven by a motion link without per-link joints. |
| The print check misreads curved faces (tooth flanks, treads) | The slice pass; the generator's own knowledge of its faces; the check is verified against known good and bad shapes in tests. |
| Strength unknowns (smallest printed diff module, printed shaft strength, hinge pin sizes at 1/10) | Steel-first defaults, conservative modules (≥ 1), and calibration coupons whose results feed the profile |
| The Ackermann finding contradicts the usual rule | Two independent calculations agree. The generated linkage is also driven in SolidCraft and its measured angles compared. |
| Design parameters as the profile clutter the user's parameter list | They use one `print_` prefix, are made only when first needed, and can be removed by the *Printer* command. |
| Hardware not inserted as 3D models | D3. The hardware list is exact, and phase 7 adds a Hardware panel that totals it. |
| Licensing | Original geometry from rules and dimensions. Nothing copied from CC BY-NC projects or GPL code. |

**Questions for you, beyond decisions D1–D8:**

1. Should any part be added or dropped, or moved earlier? The research suggests wheels first, as the
   highest demand and lowest risk.
2. Which scale matters most to you for the presets and the printed reference parts: 1/10, 1/16
   or 1/24?
3. Which printer and nozzle will the reference prints use? Its profile becomes the test default.
