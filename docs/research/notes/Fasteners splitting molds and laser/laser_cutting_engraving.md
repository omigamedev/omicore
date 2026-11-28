# Laser cutting and engraving for RC makers: what a SolidCraft laser plugin should make, and how to export it to LightBurn

Research date: 2026-11-28. Pages marked as fetched were opened and read. Items tagged **(search snippet, unverified)** come only from a search-result summary, and the page itself was not read. Items tagged **(from memory, unverified)** have no fetched source and need checking before anyone relies on them.

## 1. LightBurn import: formats, colour-to-layer mapping, units, and geometry clean-up

### Takeaway
LightBurn imports AI, SVG, DXF, PDF and PLT/HPGL vectors (plus bitmaps), but importing never brings cut settings with it. It puts imported vectors on its 30 numbered colour layers by colour. SVG colours should match the LightBurn palette exactly. DXF colours are matched to the nearest palette colour from the ACI's fixed RGB value, and DXF layer names are ignored. A SolidCraft export lands on the right layers when it writes exact palette hex values in SVG, picks ACI numbers that map to one layer each in DXF, states mm units, closes contours, and turns text into outlines. Writing an .lbrn2 file (section 2) is the only route that also delivers speed, power and passes.

### Cited Findings
**Import and export formats**
- LightBurn 2.1 imports these vector or mixed formats: `.ai`, `.svg`, `.dxf`, `.pdf`, `.plt`/`.hpgl`. Image formats: `.png`, `.jpg`/`.jpeg`, `.bmp`, `.gif`, `.tif`/`.tiff`. — [LightBurn docs 2.1, Creating and Importing Artwork](https://docs.lightburnsoftware.com/2.1/GetStarted/CreatingAndImportingArtwork/)
- "LightBurn is not able to import embedded fonts." Users must install the fonts or convert text to paths in the source program. If nothing imports, the status bar shows "Nothing Imported". — [LightBurn docs 2.1, Creating and Importing Artwork](https://docs.lightburnsoftware.com/2.1/GetStarted/CreatingAndImportingArtwork/)
- Importing a `.lbrn`/`.lbrn2` file brings in only the graphics. Open must be used to load cut settings and other project data. G-code import brings geometry only, not speed or power. Export always offers `.ai`, `.svg` and `.dxf` (plus png/jpg/bmp when a single image is selected), and "Exports do not save cut settings or project settings". — [LightBurn docs 2.0, File Management](https://docs.lightburnsoftware.com/2.0/Reference/FileManagement/)
- The 2.1 File-menu reference also lists `.nc` among vector imports and `.tga` and `.webp` among images. **(search snippet, unverified)** — [LightBurn docs 2.1, File Menu](https://docs.lightburnsoftware.com/2.1/Reference/UI/FileMenu/)

**Official layer colours (fetched table)**
- 00 #000000 · 01 #0000FF · 02 #FF0000 · 03 #00E000 · 04 #D0D000 · 05 #FF8000 · 06 #00E0E0 · 07 #FF00FF · 08 #B4B4B4 · 09 #0000A0 · 10 #A00000 · 11 #00A000 · 12 #A0A000 · 13 #C08000 · 14 #00A0FF · 15 #A000A0 · 16 #808080 · 17 #7D87B9 · 18 #BB7784 · 19 #4A6FE3 · 20 #D33F6A · 21 #8CD78C · 22 #F0B98D · 23 #F6C4E1 · 24 #FA9ED4 · 25 #500A78 · 26 #B45A00 · 27 #004754 · 28 #86FA88 · 29 #FFDB66 · tool layer T1 #F36926 · tool layer T2 #0C96D9. The page also gives the same values as RGB triples. — [LightBurn docs, Layer Colors](https://docs.lightburnsoftware.com/LayerColors.html)
- On import, LightBurn "will attempt to match the colors used to the default LightBurn color palette". The page recommends exact matches so that "layers are created correctly". It offers palette files for Inkscape/GIMP (`.gpl`), CorelDRAW (`.xml`) and Adobe/Affinity (`.ase`). The page says nothing about nearest-colour matching or DXF colour indices. — [LightBurn docs, Layer Colors](https://docs.lightburnsoftware.com/LayerColors.html)
- A forum user's colour-picker reading gave T2 as #0C90D1, against #0C96D9 in the docs. **(search snippet, unverified)** — [LightBurn forum, RGB values for T1 and T2 layers](https://forum.lightburnsoftware.com/t/rgb-values-for-t1-and-t2-layers/60580)
- A forum user who exported each colour found that LightBurn's DXF export gives different RGB values, with C05 and T1 coming out the same colour. **(search snippet, unverified)** — [LightBurn forum, Lightburn palette](https://forum.lightburnsoftware.com/t/lightburn-palette/108400)
- Users have opened forum threads titled "Color to layer matching not working for C29 and T1 (instead of T1 and T2)" and "Layer color import from SVG temperamental for C11, C23, C27". Only the titles were seen. — [forum thread 100008](https://forum.lightburnsoftware.com/t/color-to-layer-matching-not-working-for-c29-and-t1-instead-of-t1-and-t2/100008); [forum thread 107891](https://forum.lightburnsoftware.com/t/layer-color-import-from-svg-temperamental-for-c11-c23-c27/107891/17)

**Tool layers**
- Print and Cut targets go on a Tool layer "if you don't want them cut or engraved". This shows that T1 and T2 are not sent to the laser. — [LightBurn docs 2.1, Print and Cut](https://docs.lightburnsoftware.com/2.1/Reference/PrintAndCut/)
- A preference, "Allow Importing to Tool Layers", "enables importing graphics directly onto Tool layers". The page gives no default. — [LightBurn docs 2.1, Settings/Preferences](https://docs.lightburnsoftware.com/2.1/Reference/SettingsPreferences/)

**DXF colour indices**
- Forum explanation: "LightBurn uses colours to determine which layer to place imported graphics on". DXF/DWG "use a colour index with specific fixed RGB values which don't exactly correspond to the LB layer colours, so LB will find the closest colour match". The post gives a table of ACI number → LightBurn layer: 0→C00, 5→C01, 1→C02, 3→C03, 52→C04, 30→"C05 & T1", 4→C06, 6→C07, 254→C08, 172→C09, 12→C10, 92→C11, 42→"C12 & C13", 140→C14, 202→C15, 9→C16, 163→C17, 13→C18, 173→C19, 232→C20, 83→C21, 21→C22, 221→C23, 231→C24, 206→C25, 32→C26, 138→C27, 91→C28, 31→C29, 142→T2. The author adds: "I can't guarantee anything!" — [LightBurn forum, import multiple DXF alignment issue, post 2](https://forum.lightburnsoftware.com/t/import-multiple-dxf-alignement-issue/130548/2)
- DXF layer names are ignored. LightBurn creates new layers from the colours and names them C00, C01 and so on. **(search snippet, unverified)** — [LightBurn forum, DXF Import and Layers](https://forum.lightburnsoftware.com/t/dxf-import-and-layers-5-in-acad-results-in-1-in-lb/42020)

**SVG units and DPI**
- SVG import settings offer "96 DPI" (described as "the default for Inkscape") or "72 DPI" ("the default for Adobe Illustrator"). The advice is: "If SVGs import at the wrong scale, try the other option". — [LightBurn docs 2.1, Settings/Preferences](https://docs.lightburnsoftware.com/2.1/Reference/SettingsPreferences/)
- User analysis: the document's width and height set the size, and the viewBox sets the scale. When the viewBox aspect ratio does not match, Inkscape scales by height while LightBurn scales by width. Inkscape documents in px units import at the wrong scale. LightBurn ignores stroke width, so users should size by the geometric bounding box. **(search snippet, unverified; user reports)** — [LightBurn forum, Same svg has different scale in different programs](https://forum.lightburnsoftware.com/t/same-svg-has-different-scale-in-different-programs/177633)
- A Carbide Create user found that LightBurn imports SVGs correctly when the input units are mm. **(search snippet, unverified)** — [Carbide3D community, SVG scaling from CC to LightBurn](https://community.carbide3d.com/t/svg-scaling-from-cc-to-lightburn/22796)
- Bug report: SVG `font-size` given in absolute CSS units (mm, cm, in) is not converted per the SVG specification, so text comes out about 3.78 times too small. **(search snippet, unverified)** — [LightBurn forum, SVG font-size absolute units bug](https://forum.lightburnsoftware.com/t/bug-svg-font-size-with-absolute-css-units-mm-cm-in-is-not-converted-per-svg-specification/189553)

**DXF units and text**
- DXF import settings include "Auto-detect units if possible", a unit selection used "if the units are not contained in the file", "Auto-close tolerance (mm)" (how close nodes must be to be closed onto a shared path), and "Ignore Text Objects" (skips DXF text such as dimensions and notes). Defaults are not stated. — [LightBurn docs 2.1, Settings/Preferences](https://docs.lightburnsoftware.com/2.1/Reference/SettingsPreferences/)

**Closed paths, duplicates and overlaps**
- Kerf Offset "only works with shapes that are closed". — [LightBurn docs 2.0, Line Mode](https://docs.lightburnsoftware.com/2.0/Reference/CutSettingsEditor/LineMode/)
- Delete Duplicates removes objects that are identical in size, shape and position, and the 2.0 docs say they must be ungrouped. Partly overlapping lines are not flagged. "Remove overlapping lines" in the Laser window's Optimization Settings removes overlaps when output is generated. Auto-Join joins segments whose endpoints are within about 0.05 mm. Close Path and Close Selected Paths With Tolerance close open shapes. **(search snippet, unverified)** — [LightBurn docs 2.0, Delete Duplicates](https://docs.lightburnsoftware.com/2.0/Reference/DeleteDuplicates/); [LightBurn docs 1.7, Close Selected Paths With Tolerance](https://docs.lightburnsoftware.com/1.7/Reference/CloseSelectedPathsWithTolerance/); [LightBurn forum, Removing individual overlapping vectors](https://forum.lightburnsoftware.com/t/removing-individual-overlapping-vectors/58902)
- When Kerf Offset is active, "remove overlapping lines" no longer works. **(search snippet, unverified; forum report)** — [LightBurn forum, Kerf setting + Remove Overlapping lines](https://forum.lightburnsoftware.com/t/kerf-setting-remove-overlapping-lines/187375)

### Inferences
- **SVG for LightBurn.** Use stroke colours exactly equal to the palette hex values above. SolidCraft's 1:1 mm SVG should carry `width="…mm" height="…mm"` with a viewBox of the same numbers, so that scale does not depend on the 96/72 DPI setting or on the viewBox ambiguity. Text should be written as outlined paths, not `<text>`, because of the embedded-font and font-size problems.
- **DXF for LightBurn.** The layer-name part of SolidCraft's DXF profile does nothing in LightBurn; only the colour counts. Pick ACI values that map to a single layer: 5→C01, 1→C02, 3→C03, 52→C04, 4→C06, 6→C07, 254→C08, 172→C09, 12→C10, 92→C11, 140→C14, 9→C16. Avoid 30 (C05/T1 collision) and 42 (C12/C13). Also avoid ACI 0 (ByBlock) and ACI 7 (white/black), whose mapping is not documented. Write `$INSUNITS` = 4 (mm), but warn users about the "Auto-detect units" and manual-unit settings.
- **A LightBurn DXF profile could map** cut → ACI 1 (C02 red), etch/score → ACI 5 (C01 blue), pockets (fill engrave) → ACI 3 (C03 green), cut text → ACI 6 (C07 magenta), and outline/annotation → a colour that is set not to output in a template. Every role needs its own ACI so it lands on its own layer. A user who opens a template .lbrn2 first and then imports gets settings from the template's layers, the same approach the Inkscape "Send to LightBurn" author suggests (section 7).
- Kerf Offset and Fill both need closed contours. Before export the plugin should join coincident endpoints and remove exact duplicates, such as an edge shared by two pockets, rather than leave this to LightBurn's Auto-Join, Delete Duplicates or Remove Overlapping Lines.
- Annotations in T1 colour (#F36926) may not reach T1 unless "Allow Importing to Tool Layers" is on, and DXF ACI 30 collides with C05. Annotations are therefore safer in .lbrn2 (CutIndex 30) or left out of SVG/DXF exports.

### Gaps
- How LightBurn treats DXF ARC, ELLIPSE, SPLINE and LWPOLYLINE bulge entities: no source found. Its native geometry is lines and cubic Béziers (section 2), so it presumably converts them; this is not verified.
- Whether LightBurn honours `$INSUNITS`: not documented. A search summary mentioned one forum user's report that it does, but the thread was not identified.
- Whether SVG import uses stroke colour, fill colour or both to choose the layer, and how filled shapes are handled: not found.
- How DXF ACI 7 and 0, true colour (group code 420) and ByLayer colours are mapped: not found.
- The default values of the import settings: not documented on the fetched page.

## 2. The .lbrn2 project file: structure, documentation status, and existing writers

### Takeaway
`.lbrn2` is plain XML. It is not officially documented, but LightBurn staff tell developers to read it in a text editor, and at least three open projects write it: boxes.py (Python), lbrnts (TypeScript) and LaserPost (an Autodesk CAM post-processor). The structure is a `LightBurnProject` root, one `CutSetting` per layer keyed by `index`, and `Shape` elements that point at a layer through `CutIndex`. Paths are stored as a vertex list plus a primitive list in mm. Staff give the units as power in %, speed in mm/s and kerf offset in mm.

### Cited Findings
- The root element looks like `<LightBurnProject AppVersion="0.9.24" FormatVersion="1" MaterialHeight="0" MirrorX="True" MirrorY="True">`. "MirrorX and MirrorY define what origin was used to create the file": False/True is bottom-left and True/False is top-right. — [LightBurn forum, LBRN2 File Documentation](https://forum.lightburnsoftware.com/t/lbrn2-file-documentation/52174)
- There is one `CutSetting` per cut layer, and its `index` is the key that Shapes reference through `CutIndex`. Example shapes: `<Shape Type="Group" CutIndex="0">` and `<Shape Type="Path" CutIndex="4" VertID="20" PrimID="12">`. `Rect` has `W`, `H` and `Cr` (corner radius), with its reference point at the centre. `XForm` is a 6-value affine matrix (m11 m12 m21 m22 m31 m32), for example `<XForm>-1 0 0 -1 320 0</XForm>`, and a group's transform is applied after its children's. `VertList` entries are `V{x} {y}` in mm followed by control-point data (`c0x`, `c0y`, `c1x`, `c1y`, with a trailing `S` for smooth points), for example `V10 20c0x1c1x1` for a straight-line vertex and `V10 20c0x10c0y24c1x10c1y12S` for a Bézier vertex. `PrimList` entries are `L{start} {end}` or `B{start} {end}` (vertex indices). — [LightBurn forum, LBRN2 File Documentation](https://forum.lightburnsoftware.com/t/lbrn2-file-documentation/52174)
- **boxes.py's writer** produces `LightBurnProject AppVersion="1.0.06" FormatVersion="1" MaterialHeight="0" MirrorX="False" MirrorY="False"`. Each `CutSetting` gets only three children, `index`, `name` and `priority`, each with a `Value` attribute. Its layer table: Etch = index 3 (green), priority 0; Deep Etch = 6 (cyan), 1; C07 = 7 (magenta), 2; C04 = 4 (yellow), 3; C08 = 8 (grey/white), 4; Inner Cut = 1 (blue), 5; Outer Cut = 0 (black), 6. Red annotations go to a `CutSetting type="Tool"` with index 30 (T1), commented "is not cut at all" and "tool layer do not support names". Paths are written as `V{x} {y}c0x1c1x1` vertices with `L{a} {b}` and `B{c} {d}` primitives, and a pure line loop is written as `LineClosed`. Parts become `Shape Type="Group"` with `Children`. Text becomes `Shape Type="Text"` with `Font`, `H`, `Str`, `Bold`, `Italic`, `Ah`, `Av` and an `XForm`, with the code comment "1mm = 1.75 Lightburn H units". A `Notes` element with `ShowOnLoad="1"` stores the generator settings URL. — [boxes.py source, boxes/drawing.py](https://github.com/florianfesti/boxes/blob/master/boxes/drawing.py)
- LightBurn staff (Oz): "If you open an LBRN or LBRN2 file in a text editor and look for CutSetting it should be pretty clear how the data is stored", and "Both file types use the same overall structure, and the cut settings are stored identically." The older `.lbrn` stores path data as child elements, for example `<V vx="357" vy="141" c1x="293.41559" c1y="102.6198"/>` and `<P T="L" p0="0" p1="1"/>`. — [LightBurn forum, LBRN or LBRN2 XML file documentation](https://forum.lightburnsoftware.com/t/lbrn-or-lbrn2-xml-file-docuumentation/42317)
- Staff (Oz) shared the per-sub-layer `CUT_PARAMS` struct. Its members include `minPower`, `maxPower`, `minPower2`, `maxPower2`, `speed`, `numPasses`, `kerf`, `enableLaser1`, `frequency` and `zOffset`. The units, as commented in the struct: power "in percent (machine uses percent x 163.83)", speed "in mm/sec (machine uses micrometers/sec IE mm/sec x 1000)", frequency in Hz, and "Kerf offset in mm". `tabCount` belongs to a separate `TAB_PARAMS`, and `priority` and `Name` are per layer. Asked for the full list, Oz said: "It's not a small list." The thread's original poster, not staff, reports that "Omitting a field is identical to writing its default". — [LightBurn forum, definitive list of parameters in a .clb file](https://forum.lightburnsoftware.com/t/looking-for-a-definitive-list-of-parameters-stored-in-a-clb-file/191415)
- **lbrnts** is "A type-safe library for parsing and writing LightBurn files" (TypeScript). It provides `LightBurnProject.parse(...)` and the classes `CutSetting` (`speed` "in mm/s", `maxPower`/`minPower` "0-100%", `numPasses`), `ShapePath` (`verts` with x/y and optional c0x/c1x controls, `prims` with type 0 = LineTo and 1 = BezierTo, `isClosed`, `cutIndex`) and `ShapeRect`, plus `generateLightBurnSvg(project)`. — [lbrnts README (npm 0.0.20)](https://cdn.jsdelivr.net/npm/lbrnts@0.0.20/README.md). The repository appears to be tscircuit/lbrnts **(search snippet, unverified)**.
- **LaserPost** consists of "Autodesk CAM post-processors (Fusion 360, Inventor, HSMWorks) that generate vector files from CAM operations", in two variants, "LaserPost for LightBurn" and "LaserPost for SVG". It handles "ellipses and paths using Bezier curves", and "All laser configuration is maintained in the CAM and post setup, allowing for LightBurn projects to be created with all settings." It is MIT-licensed. — [GitHub, nuCarve/laserpost](https://github.com/nuCarve/laserpost)
- boxes.py's web UI offers "lbrn2" as an output format, and the file opens directly in LightBurn with cut settings; the CLI flag is `--format=lbrn2`. Reported problems include occasional 500 errors and parts importing at 92 mm instead of 100 mm, fixed by setting `inner_corners` to "corner". **(search snippet, unverified)** — [LightBurn forum, Added native Lightburn output to Boxes.py](https://forum.lightburnsoftware.com/t/added-native-lightburn-output-to-boxes-py/63697)
- Developers have asked on the forum whether the format is documented or open-sourced, and it has no official documentation. **(search snippet, unverified)** — [LightBurn forum, Is LightBurn File Format (lbrn2) documented or open sourced?](https://forum.lightburnsoftware.com/t/is-lightburn-file-format-lbrn2-documented-or-open-sourced/56221)

### Inferences
- A minimal working writer, modelled on boxes.py, needs: the XML declaration, the `LightBurnProject` root, one `<CutSetting type="Cut">` per role with `<index Value=…/>`, `<name Value=…/>` and `<priority Value=…/>`, then one `Shape Type="Path"` per contour with `VertList`/`PrimList`. Adding `<speed Value=…/>`, `<maxPower Value=…/>`, `<minPower Value=…/>`, `<numPasses Value=…/>` and `<kerf Value=…/>` would deliver "layers already set". The member names come from staff, but the `<name Value="…"/>` spelling of the new elements is inferred from the boxes.py pattern; save a project from LightBurn and diff it to confirm.
- Speed should be written in mm/s whatever display units the user has chosen. Power is a 0–100 percentage.
- `priority` controls cut order. boxes.py puts etching first, then inner cuts, then outer cuts, which is the right default for RC plates: parts should not drop out of the sheet before their holes are cut.
- Tool layer T1 is index 30 in boxes.py, so T2 is probably 31 **(from memory, unverified)**. These layers suit registration marks, jig outlines and dimension notes.
- I recall `type="Scan"` for Fill layers and a separate `CutSetting_Img` element for image layers **(from memory, unverified)**. Verify against a saved file before writing pockets as Fill layers.
- Because the format is undocumented, the exporter should be checked by opening its output in a current LightBurn version, and the plugin should keep SVG and DXF exports as a fallback.

### Gaps
- No official schema. The XML encoding of layer modes (Line, Fill, Offset Fill, Image), the per-layer output on/off flag, air assist, the sub-layer structure and Text font handling were not verified.
- The coordinate convention was not established: whether Y points up, and how MirrorX/MirrorY change shape coordinates.
- The licences of boxes.py and lbrnts were not checked. This matters if code is ported rather than reimplemented. LaserPost is MIT.
- How LaserPost maps Fusion cutting modes (through, etch, vaporize) and tool kerf to LightBurn layers is not stated in its README.

## 3. Kerf and fit: typical values, compensation, and test coupons

### Takeaway
Kerf on a diode laser follows the focused spot size, roughly 0.06–0.11 mm by forum and spec data. Kerf on a CO2 laser is about 0.2–0.25 mm in 3–6 mm sheet by Stanford's Epilog table, and other machines vary from about 0.15 to 0.3 mm. Every source agrees on the compensation rule: offset each contour by half the kerf, outward on outer contours and inward on holes. LightBurn's Kerf Offset does exactly this on closed shapes and reverses the direction for shapes nested inside others automatically. The value is machine-specific, so the plugin should either build it into the geometry or set it on the layer, never both, and should provide a calibration coupon.

### Cited Findings
**Typical kerf values**
- Stanford BDML table, for an Epilog laser at the Lab64/LFL shop. The laser type is not stated per row; Epilog's standard machines are CO2 (from memory). Values: 1/4" plywood kerf 0.254 mm (radius 0.127); 1/4" acrylic 0.254 mm; 1/8" (≈3 mm) acrylic 0.2 mm (radius 0.1); 6 mm Duron hardboard 0.254 mm; 3 mm Duron 0.2 mm (radius 0.1). — [Stanford BDML, Adding offset for kerf](https://bdml.stanford.edu/pmwiki/pmwiki.php/Main/AddingOffsetForKerf)
- Kerf varies by machine: one service reports about 0.3 mm on one machine and about 0.15 mm on another. **(search snippet, unverified)** — [hackaday.io project log](https://hackaday.io/project/164732/log/163290)
- From the diode spot-size discussion: a measured spot of about 0.06 mm on a 5 W Sculpfun S9; advertised beams of 0.08 × 0.08 mm (Roly, ~10 W) and 0.08 × 0.06 mm (Genmitsu Jinsoku LC-40, 10 W); a square 0.08 mm beam cutting at 45° is 0.113 mm wide; higher-wattage Sculpfun modules measured about twice their advertised spot. "The kerf is determined by the size and shape of the beam at focus." "Higher power with the same beam size can burn a wider swatch due to the extra heat." All posters are users, and the thread gives no CO2 values. — [LightBurn forum, Kerf vs. Wattage](https://forum.lightburnsoftware.com/t/kerf-vs-wattage/102033)
- xTool's published spot sizes are about 0.06 × 0.04 mm for the 10 W module and 0.08 × 0.06 mm for the 20 W module. **(search snippet, unverified)** — [xTool S1 product page](https://uk.xtool.com/collections/s1-collection/products/xtool-s1-laser-cutter)
- In a CO2 wood-cutting study, laser power and cutting speed had significant effects on kerf width. **(search snippet, unverified)** — [BioResources article](https://bioresources.cnr.ncsu.edu/?p=52102)

**How compensation works**
- "The laser kerf should be the **radius** of the laser spot size, or half of the cut width." In CorelDraw, add a contour "either outside or inside as necessary, with an offset equal to the kerf radius". In Onshape, use the Kerf Compensation custom feature before exporting DXF. — [Stanford BDML](https://bdml.stanford.edu/pmwiki/pmwiki.php/Main/AddingOffsetForKerf)
- LightBurn Kerf Offset moves the laser path "to the outside of closed shapes (for positive values) or the inside (for negative values)" and works only on closed shapes. — [LightBurn docs 2.0, Line Mode](https://docs.lightburnsoftware.com/2.0/Reference/CutSettingsEditor/LineMode/)
- LightBurn's kerf guide adds these points:
  - Shapes inside other shapes on the same layer have their offset direction reversed, so holes come out at the right size.
  - The goal is that "the edge of the cut matches the edge of the art".
  - The offset changes only the machine output and the Preview, not the artwork.
  - A value that is too large gives parts that are too tight.
  - Offset cuts need extra spacing between parts.
  - For tabs in different material thicknesses, use the Tab and Slot Resizer rather than Kerf Offset.
  - For non-circular beams, use the larger axis value or test at 45°.
  - Vernier test: Cut (red) and Score (black) layers, Kerf Offset set to 0 during the test, result = D.E / 40. The worked example gives 2.3 / 40 = 0.0575 mm.
  - Box joints are included to check the result.

  — [LightBurn docs 2.1, Test Kerf Offset](https://docs.lightburnsoftware.com/2.1/Guides/Test-KerfOffset/)
- Forum users disagree on whether LightBurn's field takes half or full kerf. One reports that 1 mm moves the lines by 1 mm. **(search snippet, unverified)** — [LightBurn forum, Definitive reference on kerf setting](https://forum.lightburnsoftware.com/t/definitive-reference-on-kerf-setting/109902)
- boxes.py's `burn` setting is "basically the radius of the laser - or half the width of the laser cut". To find it, cut a rectangle, measure how much undersize it is and use about half the difference, or use the BurnTest generator. Bigger values give a tighter fit, and CNC routers use 0. — [boxes.py user manual](https://florianfesti.github.io/boxes/html/usermanual.html)
- boxes.py applies burn correction inside its low-level drawing commands. **(search snippet, unverified)** — [boxes.py API, burn correction](https://florianfesti.github.io/boxes/html/api_burn.html)
- One LightBurn user sets the boxes.py burn to 0 and applies Kerf Offset in LightBurn instead. **(search snippet, unverified)** — [LightBurn forum, Problems using boxes.py](https://forum.lightburnsoftware.com/t/problems-using-boxes-py/149209)
- MakerCase's generator "cuts everything bigger by 1/2 the kerf". **(search snippet, unverified)** — [Glowforge community, Secrets to MakerCase](https://community.glowforge.com/t/secrets-to-makercase/16532)
- The Onshape Kerf Compensation FeatureScript offsets all cut edges of a planar part by half the kerf. The Laser Joint author reports good results in 6 mm wood or acrylic with no joint allowance plus 0.008" kerf and 0.001" allowance in Kerf Compensation. **(search snippet, unverified)** — [Onshape forum, adaptive finger joints for laser-cut structures](https://forum.onshape.com/discussion/4163/adaptive-finger-joints-for-streamlined-design-of-laser-cut-structures)
- A Lasersaur list thread argues that predicting compensation is often unnecessary: cut test pieces with a range of fits and pick the one that works. **(search snippet, unverified)** — [Lasersaur Google group, Kerf compensation](https://groups.google.com/g/lasersaur/c/1JiAPq7yR2I)
- The HPI "kerf-canceling mechanisms" paper (UIST 2020) proposes designs, gear pairs among them, that keep working across kerf values. **(search snippet, unverified)** — [HPI, Kerf-Canceling Mechanisms (PDF)](https://hpi.de/oldsite/fileadmin/user_upload/fachgebiete/baudisch/projects/kerf-canceling_mechanisms/UIST2020-ThijsRoumen-KerfCancelingMechanisms.pdf)

### Inferences
- LightBurn's "edge of cut matches edge of art" definition, boxes.py's `burn`, Stanford's "kerf radius" and Onshape's "half the kerf" all describe the same quantity: half the measured cut width. The 0.0575 mm vernier result implies a kerf of about 0.115 mm, which fits a diode or a fine CO2 setup. LightBurn's per-layer value is therefore half the kerf. The forum dispute is probably over whether users measure cut width or part undersize.
- Building the offset into the geometry, outward on outer contours and inward on holes, is the only approach that also works in xTool Creative Space, K40 Whisperer and LaserGRBL, which have no equivalent field. Writing it into `.lbrn2` `kerf` instead keeps the geometry nominal and lets the user tune at the machine. The plugin should offer both and make sure only one is active, for example by writing `kerf` = 0 when the geometry is already compensated.
- Built-in offsets break shared-edge (common-line) cutting, so the two options exclude each other.
- Starting values for a material table, all to be calibrated:
  - Diode 5–20 W in 3 mm ply or MDF: half-kerf 0.04–0.06 mm. This is extrapolated from 0.06–0.11 mm spot sizes plus heat widening; no primary measurement was found.
  - CO2 40–100 W in 3 mm ply, MDF or acrylic: half-kerf about 0.08–0.13 mm, from Stanford's 0.2–0.254 mm kerf.
- The coupons worth generating are a LightBurn-style vernier kerf test, a slot comb with widths stepping 0.05 mm around nominal sheet thickness, a hole gauge for pins and shafts (2, 3 and 4 mm, M3 clearance, bearing ODs), and a finger-joint pair. Engrave the parameters on each coupon.

### Gaps
- No primary source gave a measured kerf for diode lasers (5–40 W) in 3 mm plywood, MDF or acrylic. The Thunder Laser kerf article returned HTTP 403 and was skipped.
- No CO2 kerf data was found tied to tube power (40–100 W) and 3 mm materials, beyond Stanford's Epilog table.
- No source quantified how much multiple passes, typical of diode cutting, widen the kerf.

## 4. Materials: safe, never, diode against CO2, and engraving 3D prints

### Takeaway
PVC and vinyl, ABS, HDPE, polycarbonate, fibreglass, coated carbon fibre, PTFE and polystyrene foam are on fab-lab "never" lists. Plywood, MDF, cast acrylic, card, felt, cork, real leather and paper are commonly allowed, though labs disagree about MDF, Delrin and polypropylene. Lexan RC bodies and vinyl decals are therefore out of scope for a laser; the plugin should make templates for them instead. A blue 450 nm diode passes through clear acrylic and is reflected by blue and white material, so with a diode only dark, opaque acrylic, wood and dark filaments work. Vendor-claimed single-pass limits grow with diode power, roughly 3–8 mm plywood at 10 W up to 15 mm at 40 W.

### Cited Findings
**Never-cut lists**
- The Tulane makerspace list, which says it is "adapted, and to a large degree copied, from ATX Hackerspace", gives:
  - PVC, vinyl and artificial leather: "Emits pure chlorine gas when cut".
  - ABS: "Emits cyanide gas and tends to melt".
  - Polycarbonate/Lexan: "Cuts very poorly, discolor, can catch fire"; it "strongly absorbs infrared radiation". Listed as not safe above 1 mm.
  - HDPE: "Catches fire and melts".
  - Polystyrene foam: "the #1 material that causes laser fires!!!".
  - Fibreglass: "Emits fumes".
  - Coated carbon fibre: "Emits noxious fumes". Thin uncoated mat is listed as cuttable, with some fraying.
  - Polypropylene foam: "Catches fire".

  It also warns that "a material not listed here is NOT necessarily safe". — [Tulane Makerspace, Laser Cutter Materials](https://makerspace.tulane.edu/index.php/Laser_Cutter_Materials)
- Emory's prohibited list, which gives no reasons:
  - Plastics: "PVC/ Any plastic containing or chlorine", "Polycarbonate, Lexan", "Vinyl", "Polytetrafluoroethylene (PFTE), Teflon", "HDPE", "Coated Carbon Fiber", "Fiberglass", "Polyoxymethylene, Delrin", "Polypropylene", "Rubber, Elastomer", polystyrene and foam boards, and "Tritan copolymer".
  - Adhesive and coated materials: "Self-adhesive material or material with sticky backing", "Materials marked flame-retardant".
  - Leather: "Chromium tanned leather", "Pleather or artificial leather".
  - Wood: "Formaldehyde containing MDF, HDF, Engineered", "Coniferous and oily woods".

  — [Emory SDL, Prohibited laser cutter materials](https://ats.emory.edu/sdl/student-resources/prohibited-laser-cutter-materials.html)
- Harvard GSD Fab Lab:
  - Do not cut: PVC, ABS, HDPE, foam core (polystyrene), MDF, plywood over 1/8", Masonite, glass, metal, vinyl and reflective materials.
  - Approved: paper and boards, natural wood and veneer under 1/8", plywood under 1/8", "Woven Cotton, Leather, Wool Felt, Cork", acrylic under 1/4", and "PETG (Mylar)".
  - Ask staff first: corrugated cardboard.

  — [Harvard GSD Fab Lab, Material for Laser Cutting](https://fablab.gsd.harvard.edu/places/laser-cutter/laser-material/)

**Allowed materials, and where labs disagree**
- Tulane/ATX allow cutting and engraving of plywood (glue layers "might become exposed"), MDF, cast acrylic ("cuts and etches very well"), cardboard ("May start fires if too thick"), cork, Delrin, real leather ("Real leather only"), felt ("Not plastic coated or impregnated") and "PLA (3d printed model)". Extruded acrylic "cuts but doesn't etch well". Paper can be cut; engraving is marked "?". — [Tulane Makerspace](https://makerspace.tulane.edu/index.php/Laser_Cutter_Materials)
- The labs conflict:
  - MDF: allowed by Tulane, banned outright by Harvard, banned by Emory when it contains formaldehyde.
  - Delrin/POM: allowed by Tulane, banned by Emory.
  - Leather: Harvard approves leather generally; Emory bans chrome-tanned leather.

  — [Tulane](https://makerspace.tulane.edu/index.php/Laser_Cutter_Materials); [Harvard GSD](https://fablab.gsd.harvard.edu/places/laser-cutter/laser-material/); [Emory](https://ats.emory.edu/sdl/student-resources/prohibited-laser-cutter-materials.html)

**Diode compared with CO2**
- Clear PMMA hardly absorbs light above about 400 nm, so a 450 nm beam passes through. Blue acrylic reflects the blue beam, as white acrylic does. Opaque dark acrylic (black, red, green) cuts. Coating clear sheet with black paint or tape is a workaround that leaves poor edges. CO2 at about 10.6 µm is absorbed well by acrylic. **(search snippet, unverified)** — [Snapmaker forum, clear acrylic](https://forum.snapmaker.com/t/laser-engrave-cutting-for-clear-acrylic/7000/5); [TwoTrees guide](https://eu.twotrees3d.com/blogs/twotrees-blog/how-to-cut-acrylic-with-a-diode-laser-complete-guide); [Creality Falcon guide](https://www.crealityfalcon.com/blogs/laser-academy/how-to-cut-clear-acrylic-with-a-diode-laser); [Atomm, laser acrylic](https://www.atomm.com/tr/c/laser-acrylic)
- Vendor single-pass limits from a reseller's copy of the xTool S1 spec sheet: 40 W cuts 15 mm basswood plywood and 15 mm black acrylic; 20 W cuts 10 mm plywood and 8 mm black acrylic; 10 W cuts 3 mm plywood. Another xTool page in the same search gave 8/10/15 mm for 10/20/40 W, so the 10 W figure conflicts. **(search snippet, unverified; vendor claims)** — [Swing Design, xTool S1 40W module](https://www.swingdesign.com/collections/xtool-laser-cutters-engravers/products/xtool-s1-40w-laser-module)
- xTool's own test: the 20 W module cut 8 mm solid wood in one pass; the 10 W module could not. **(search snippet, unverified)** — [xTool, 20W module material testing](https://xtool.com/blogs/news/xtool-20w-laser-module-material-testing)

**Engraving 3D-printed PLA and PETG**
- A Bambu Lab H2D laser-module user writes: "you are never going to be able to engrave white PLA". Only colours on Bambu's supported list engrave reliably. "PLA Matte - Ash Gray" worked while "PLA Basic - Gray" did nothing, and results on very dark colours were mixed. The part's height must be measured ("Targeted-Measure") or the machine assumes 1 mm and the focus is wrong, and the preview shifts after measuring. Another user reports a "mandatory 30s exhaust purge" and 10–20 minutes per part including setup. All posters are users. — [Bambu Lab forum, engraving PLA prints with the H2 laser module](https://forum.bambulab.com/t/how-to-engrave-your-pla-prints-with-your-h2-laser-module/194292)
- An IR diode works mainly well on black and dark filaments, while the blue diode leaves a more melted look. **(search snippet, unverified; user report)** — [Bambu Lab forum, Laser engraving 3d printed parts](https://forum.bambulab.com/t/laser-engraving-3d-printed-parts/74296)
- PLA and PETG lasering "shouldn't be any more dangerous than printing it", giving off a tiny amount of gas and particulates. **(search snippet, unverified; anecdotal)** — [Snapmaker forum, CNC and laser engraving PETG](https://forum.snapmaker.com/t/cnc-and-laser-engraving-petg/22897)

### Inferences
- **Hard-coded block list for the plugin:** PVC and vinyl, artificial leather, ABS, polycarbonate/Lexan, HDPE, PTFE, polystyrene and PP foams, fibreglass (G10 and FR4 are glass-epoxy laminates, so they fall under fibreglass), coated carbon fibre, neoprene and chlorinated rubber (neoprene is polychloroprene, so Tulane's "only if no chlorine" rule for rubber excludes it), and self-adhesive or flame-retardant sheet.
- **Material profiles to ship:** 3 mm birch ply, 3 mm MDF (with a note that some labs ban it), cast acrylic (CO2 only, or dark opaque colours on a diode), card and chipboard, wool felt, cork, veg-tan leather, paper, and PET/Mylar film (approved by Harvard).
- On a diode, warn users that clear, blue and white acrylic, and white or transparent filament, will not cut or engrave.
- By basic optics, materials that absorb 450 nm light appear yellow, orange, red, brown, black or dark grey, while white, blue and clear reflect or transmit it. This fits the Bambu user reports; verify it with a colour swatch coupon.
- **RC consequences:** Lexan bodies cannot be lasered, so the plugin should export trim templates to print on paper or cut from card or plywood, then trace and cut by hand. Vinyl decals are banned, so decal output should go to SVG for a blade vinyl cutter, not to the laser.

### Gaps
- EVA foam, which cosplayers commonly laser, is not covered by any of the three fetched lab lists. It is unverified.
- PTFE appears only on Emory's list, without a reason. G10/FR4 is not named on any fetched list.
- No primary source on fumes from diode-engraving PLA or PETG.
- No primary diode settings for PLA, and no data on PETG engraving behaviour.
- No Sculpfun or Ortur material guides were fetched. Their thickness tables would add non-xTool vendor data.

## 5. Utilities worth building for RC and robot makers

### Takeaway
The most valuable utilities are, in order:
1. A kerf-aware joint generator for finger joints, tab-and-slot and T-slot joints with captive nuts. boxes.py and MakerCase show that demand is high, and boxes.py already writes `.lbrn2` with layers.
2. Chassis and deck plates with hole patterns that match the printed brackets from the RC plugins.
3. Laminated sheet gears with alignment-pin holes.
4. Calibration coupons.
5. Jig plates for batch-engraving printed parts, which need LightBurn Absolute Coordinates and a fixed Z height.
6. Gaskets and pads in felt or cork.
7. Lexan trim templates.

LightBurn's Print and Cut (two crosshairs on a tool layer, gantry machines only) and the newer Camera Print & Cut supply the registration for jigs.

### Cited Findings
**Box and joint generators**
- boxes.py colour convention: black = outer cut, blue = inner cut, red = comments or help lines that are not cut, green = etching; cut order green, blue, black. Joint settings include finger and space widths in multiples of material thickness, `surroundingspaces`, `extra_length` ("to allow grinding off burn marks"), stackable edges, pear-shaped mounting holes ("shaft:head" diameters, e.g. `3.5:6.5`) and `inner_corners` (loop, corner or backarc). Most output formats beyond SVG and PS need `pstoedit`. — [boxes.py user manual](https://florianfesti.github.io/boxes/html/usermanual.html)
- Boxes.py offers "finger and (flat) dovetail joints, flex cuts, holes and slots for screws, hinges, gears, pulleys and much more". **(search snippet, unverified)** — [Hackaday, boxes.py has your lasercut box needs covered](https://hackaday.com/2021/03/10/boxes-py-has-your-lasercut-box-needs-covered)
- T-slots exist in the boxes.py Python library but not in its web generators. **(search snippet, unverified)** — [Raspberry Pi magazine, Boxes.py review](https://magazine.raspberrypi.com/articles/boxes-py-review)
- MakerCase offers flat or finger-jointed edges, open or closed boxes and a kerf step before download. A user made T-slot bolt joints by modifying a MakerCase output. A Fab Academy student found its living-hinge boxes work reliably only up to 3 mm (1/8") stock and not in 12.7 mm plywood. **(search snippet, unverified)** — [Glowforge, Secrets to MakerCase](https://community.glowforge.com/t/secrets-to-makercase/16532); [Glowforge, Nespresso pod dispenser in 3 mm Baltic birch](https://community.glowforge.com/t/nespresso-pod-dispenser-in-3-mm-baltic-birch/82746); [Fab Academy 2026 week 7 documentation](https://fabacademy.org/2026/labs/charlotte/students/dorian-fritze/assignments/week07-computer-controlled-machining/Claude_Week07_CNC_Documentation/)
- The TabbedBoxMaker Inkscape extension's version 1.2 is dated 4 December 2023. **(search snippet, unverified)** — [GitHub, paulh-rnd/TabbedBoxMaker](https://github.com/paulh-rnd/TabbedBoxMaker)
- LightBurn has a "Tab and Slot Resizer" for adapting tabs to a different material thickness. — [LightBurn docs 2.1, Test Kerf Offset](https://docs.lightburnsoftware.com/2.1/Guides/Test-KerfOffset/)
- CMU's laser-cut mechanical design tutorial gives a shaft heuristic, "always support a shaft at two widely spaced points", and recommends a drawing program "with DXF output in millimeters". It gives no numeric fits. — [CMU IDeATe, Mechanical Design using the Laser Cutter](https://courses.ideate.cmu.edu/16-223/f2017/text/tut/laser-cut-design.html)

**Laminated gears**
- woodgears.ca cut a gear set in three layers on a laser that cuts "about 3 mm thickness". Spokes were only on the middle layer (spoke count 0 on the outer layers gave a plain ring and hub). The layers were glued "being careful about alignment". The gears "run really smooth and precise", needed no deburring, but have charred edges and a slight burnt smell. Shaft spacing was 6 cm. A second builder used 3 mm clear acrylic and 5 mm bamboo, and his only problem was bearing alignment. — [woodgears.ca, Laser cutting gears](https://woodgears.ca/gear/laser.html)
- Gluing laminated gears is surprisingly difficult, and alignment pins or a pin hole are a sensible addition to gear generators. **(search snippet, unverified)** — [hackaday.io log 55757](https://hackaday.io/project/19405/log/55757); [Hackaday, It's easy to make gears out of wood](https://hackaday.com/2023/06/30/its-easy-to-make-gears-out-of-wood)
- Laser cutting cannot cut at an angle, so laser-cut gears are spur gears, not helical or herringbone. **(search snippet, unverified)** — [Sculpteo, design your own gear mechanism for laser cutting](https://www.sculpteo.com/blog/2017/05/03/design-your-own-gear-mechanism-for-laser-cutting/)

**Print and Cut, cameras and jigs**
- **Print and Cut**:
  - Purpose: aligns the project to existing target positions in a design that was output earlier.
  - Targets: two crosshairs, each a single vector or group of one vertical and one horizontal line, never images. Put them on a Tool layer so they are not cut.
  - Steps: Laser Tools → Print and Cut → Start Wizard (Alt+0), then Set First and Set Second Target Position, then Scaled or No Scaling.
  - What it corrects: location, orientation and scale.
  - Requirements: gantry lasers only; a homed laser that reports its position; Absolute Coordinates, which is set automatically; jogging only through the software or keypad, never by hand.
  - Tips: place targets far apart. Targets that are too close give an "Insufficient Separation" error. Sub-millimetre alignment is achievable.

  — [LightBurn docs 2.1, Print and Cut](https://docs.lightburnsoftware.com/2.1/Reference/PrintAndCut/)
- **Camera Print & Cut** (LightBurn 2.2) uses the head camera to find three or more marks on their own layer. Four marks near the corners work best, ideally filled circles about 5 mm across, dark on light material. Galvo lasers are not supported. **(search snippet, unverified)** — [LightBurn forum, Camera Print and Cut early docs](https://forum.lightburnsoftware.com/t/camera-print-and-cut-early-docs/193140); [LightBurn forum, LightBurn 2.2 release](https://forum.lightburnsoftware.com/t/lightburn-2-2-true-nest-center-line-trace-camera-print-and-cut-and-more/193274)
- "Absolute Coordinates tells Lightburn to output graphics in your laser's work area at a location that matches their position in your Workspace." **(search snippet, unverified)** — [LightBurn docs 2.1, Coordinates and Origin](https://docs.lightburnsoftware.com/2.1/GetStarted/CoordinatesOriginBeginner/)
- Camera alignment is accurate only at the material height it was calibrated at, and must be redone when that height changes. The wizard's material-height field reportedly does not move Z. **(search snippet, unverified; user reports)** — [LightBurn forum, camera alignment at different material heights](https://forum.lightburnsoftware.com/t/camera-alignment-always-off-1-5-mm-sideways-or-1-2-cm-away-alignment-at-different-material-heights/193276)
- For batch engraving, users recommend a jig at a known location with a datum point, used with Absolute Coordinates and repeatable homing. **(search snippet, unverified)** — [LightBurn forum, camera batch engrave and starting point](https://forum.lightburnsoftware.com/t/camera-batch-engrave-and-starting-point/68949)

### Inferences
These are candidate utilities, each mapped onto what SolidCraft already has:
- **Joint and box generator.** Finger joints, tab-and-slot, T-slot with captive nut (the M3 hex nut slot sized from the nut's across-flats width and thickness plus kerf), and living hinges limited to sheets of 3 mm or less. Output as a sheet body whose flat pattern and `.lbrn2` exporter carry the roles. Expose `burn`/kerf, play and finger width as parameters, as boxes.py does.
- **RC chassis and deck plates.** A parametric plate in 3 mm ply or acrylic (CO2), or ply or dark acrylic (diode), with the same M3 hole grid, servo cut-outs, battery-strap slots and standoff holes the printed brackets use, so that laser plate and printed parts bolt together. Engrave part names and hole labels as an etch or score layer that runs before the cuts.
- **Laminated gears.** Reuse OmiGears' involute profiles, flatten them to layers of sheet thickness, and add kerf compensation on the tooth flanks (outward) and the bore (inward). Add two or more alignment-pin holes plus a keyed or D bore. For helical or herringbone teeth, rotate each layer by `(layer_thickness × tan(helix_angle) / pitch_radius)` radians (geometry, not from a source), mirroring the rotation at mid-stack for herringbone. Note that the stepped flanks only approximate a helix.
- **Calibration coupons.** Vernier kerf test, slot comb, hole gauge, finger-joint pair, and a material or colour swatch grid for diode engraving on filament.
- **Jig plate for batch engraving printed parts.** Laser-cut pockets matching each printed part's footprint, offset by clearance plus kerf, at known absolute positions. Add registration crosshairs on T1, and emit the engraving artwork already placed at the pocket positions in the same `.lbrn2`. Set Absolute Coordinates and put all engraved faces at one Z height by varying pocket depth or using stepped shims. This follows the per-height camera calibration and Bambu's measured-height requirement.
- **Gaskets and pads.** Offset the outline of a printed part's face, with bolt holes, for felt, cork, leather or PET film. Foam choice is limited to materials that are not on the block list; EVA is unverified.
- **Lexan trim templates and decals.** Export the body's cut line as a printable or card template, and decal outlines as SVG for a blade cutter. These are not laser jobs.

### Gaps
- No source gave numeric T-slot or captive-nut dimensions for laser-cut joints. ISO M3 nut dimensions (5.5 mm across flats) are from memory and unverified.
- No source covers living-hinge pattern rules (slit length, gap, bridge width against bend radius) beyond the "≤ 3 mm stock" report.
- No source was found on herringbone or helical approximation by rotated laminations. The formula above is plain geometry.
- No primary source covers kerf compensation specific to gear teeth, or backlash targets for laser-cut gears.
- Material Height and Z handling in LightBurn for non-camera users was not documented in the fetched pages.

## 6. Other laser programs: xTool Creative Space, LaserGRBL, K40 Whisperer, RDWorks

### Takeaway
None of these programs is documented as reading `.lbrn2`, so the plugin still needs SVG and DXF exports with per-program colour profiles. K40 Whisperer has the clearest fixed convention: red = vector cut, blue = vector engrave, anything else = raster engrave. This matches LightBurn's pure palette colours (C02 #FF0000, C01 #0000FF, C00 #000000), so a single SVG convention can serve both.

### Cited Findings
- K40 Whisperer reads SVG and DXF.
  - SVG: red paths are vector cut, blue paths vector engrave, and "Everything else is transferred as a raster image".
  - DXF: blue is vector engrave and everything else is cut. A layer with "engrave" in its name is vector engraved. There is no raster engraving from DXF.
  - Advice: resize the Inkscape page to the content.

  — [Scorchworks, K40 Whisperer](https://www.scorchworks.com/K40whisperer/k40whisperer.html)
- xTool Creative Space (XCS) imports SVG, DXF, PNG, JPG/JPEG and BMP, and other formats are not supported; another xTool page adds GIF and WEBP. xTool Studio V1.9 release notes (2026) add direct `.ai` import with layer structure, and Studio lists PDF among project files. No source explains how XCS maps colours to processing settings. **(search snippet, unverified)** — [xTool support, FAQs on importing images](https://support.xtool.com/article/544); [xTool Studio & Creative Space release notes](https://support.xtool.com/article/1773)
- LaserGRBL imports SVG: its 6.2.2 changelog fixes an exception on SVG import. No source confirmed DXF import. **(search snippet, unverified)** — [Softpedia, LaserGRBL changelog](https://www.softpedia.com/progChangelog/LaserGRBL-Changelog-255292.html)

### Inferences
- **Proposed "universal SVG" profile:**
  - cut = stroke #FF0000 (LightBurn C02; K40 Whisperer cut)
  - score or vector engrave = stroke #0000FF (C01; K40 vector engrave)
  - pocket or fill engrave = filled #000000 (C00; K40 raster)
  - annotations omitted, since K40 Whisperer would raster-engrave them

  Inner-before-outer order then comes from the cutting software's optimisation settings, not from separate layers.
- **K40 Whisperer DXF profile:** cut on any non-blue ACI, for example 1 (red); vector engrave on ACI 5 (blue) or on a DXF layer named "engrave". SolidCraft's DXF profile already sets layer name and ACI, so both can be satisfied at once.

### Gaps
- RDWorks import formats and its colour-to-layer behaviour were not researched (no source fetched).
- XCS's handling of SVG colours and layers (whether colours become separate processing groups) was not found.
- LaserGRBL's DXF support and its SVG unit handling were not confirmed.

## 7. Existing CAD-to-LightBurn bridges

### Takeaway
Existing bridges fall into four groups:
- Fusion 360: the LaserPost CAM post-processor, which writes LightBurn projects with settings, and DXF/SVG export add-ins.
- Onshape: community FeatureScripts (Laser Joint, Kerf Compensation, Auto Layout) chained before DXF export.
- Inkscape: extensions plus LightBurn's `.gpl` palette.
- LightBurn's own automation interfaces: UDP commands (port 19840) that load or import a file into a running LightBurn, and a new local REST API (2.2, Labs) that reads and edits designs and cut settings but deliberately cannot start jobs.

A SolidCraft exporter can combine a native `.lbrn2` file with an optional "send to LightBurn" UDP call.

### Cited Findings
**LightBurn's automation interfaces**
- UDP: "LightBurn listens on port 19840 and responds on port 19841". Commands:
  - `LOADFILE:<path>`; `FORCELOAD:<path>` (skips the unsaved-changes warning); `IMPORT:<path>` (imports at the workspace centre)
  - `LASER:<name>`; `CLOSE`; `FORCECLOSE`; `START`; `STATUS`; `PING`
  - Replies: `OK`, `!` or `?`. Messages must be bytes. Use 127.0.0.1 for the same computer.
  - On Windows, `SendUDP.exe "<file>"` launches LightBurn with a file or tells a running instance to load it.

  — [LightBurn docs 2.1, Automation with UDP](https://docs.lightburnsoftware.com/2.1/Guides/AutomationWithUDP/)
- REST API:
  - Status: ships with LightBurn 2.2 as a Labs feature and listens on localhost. Network access is off by default ("Allow API Access From Network" in Settings > Extensions).
  - Scope: lets apps "directly interact on designs, cut settings, and track usage statistics". The examples send vectors from Inkscape and 3D-model slices from FreeCAD.
  - Limits, from staff: "You cannot start a job, you cannot stop a job, you cannot view the camera through the REST API. And you never will."
  - Docs: [GitHub, LightBurnSoftware/LightBurn-REST](https://github.com/LightBurnSoftware/LightBurn-REST/)

  — [LightBurn forum, The LightBurn REST API is here](https://forum.lightburnsoftware.com/t/the-lightburn-rest-api-is-here/192868)
- Users report REST endpoints such as `GET /api/project`, `/api/layers`, `/api/cuts`, `/api/cuts/{index}` and `/api/material-library`. **(search snippet, unverified)** — [LightBurn forum, REST API access to galvo cut settings](https://forum.lightburnsoftware.com/t/rest-api-access-to-full-galvo-cut-sub-layer-settings-q-pulse-interval-scan-angle-etc/192765)

**Inkscape**
- The "Send to LightBurn" and "Save SVG" Inkscape extensions (NicholasL) were made while testing LightBurn's REST API Labs feature. "Send to LightBurn" sends graphics without changing the Inkscape document, and "Save SVG" writes a "LightBurn-friendly SVG". An optional "LightBurn Layers" palette is meant to be used with a LightBurn template file so cut settings apply after import. Code: github.com/nicholas-a11y/Inkscape. — [LightBurn forum, Inkscape extension Send to LightBurn & Save SVG](https://forum.lightburnsoftware.com/t/inkscape-extension-send-to-lightburn-save-svg/193067)
- LightBurn ships palette files for Inkscape and GIMP (`.gpl`), CorelDRAW (`.xml`) and Adobe/Affinity (`.ase`). — [LightBurn docs, Layer Colors](https://docs.lightburnsoftware.com/LayerColors.html)

**Fusion 360**
- LaserPost writes LightBurn projects and SVG from Fusion 360, Inventor and HSMWorks CAM operations, with all laser settings kept in CAM. It is MIT-licensed. — [GitHub, nuCarve/laserpost](https://github.com/nuCarve/laserpost)
- Other Fusion 360 routes:
  - LightBurn's documentation says DXF is the easiest format to export from Fusion 360.
  - The "DXF for Laser" App Store add-in ("Save DXF for Laser Cutting") claims to handle kerf.
  - Fusion360LaserCuttingUtilities exports several flat bodies from an assembly to one DXF and ignores bodies that are not flat.
  - Fusion has no native SVG export; the Shaper Origin add-in is a common workaround.

  **(search snippet, unverified)** — [LightBurn docs, Fusion 360](https://docs.lightburnsoftware.com/Fusion360.html); [Glowforge, adjusting for kerf parametrically in Fusion 360](https://community.glowforge.com/t/adjusting-for-kerf-in-your-design-parametrically-fusion-360/2946?page=5); [Gitee, Fusion360LaserCuttingUtilities](https://gitee.com/flyinglab/Fusion360LaserCuttingUtilities); [Glowforge, Fusion360 plugin to create SVGs](https://community.glowforge.com/t/fusion360-plugin-to-create-svgs-very-easily/16429)

**Onshape**
- Laser Joint (lemon1324 / Arul Suresh; V4.3.1 mentioned) creates finger joints from overlapping parts. Kerf Compensation offsets cut edges by half the kerf. Auto Layout lays parts out flat. The typical chain is place → Laser Joint → Kerf Compensation → Auto Layout → drawing/DXF. An older reply says curved-edge finger joints are not supported. **(search snippet, unverified)** — [Onshape forum, adaptive finger joints](https://forum.onshape.com/discussion/4163/adaptive-finger-joints-for-streamlined-design-of-laser-cut-structures)

### Inferences
- SolidCraft can do more than these bridges by combining in one exporter what is now spread across several tools: generation (boxes.py, Laser Joint), compensation (Kerf Compensation), layout (Auto Layout), and a settings-carrying project file (LaserPost, boxes.py lbrn2).
- "Send to LightBurn" works through UDP `IMPORT`/`LOADFILE` on 127.0.0.1:19840. This needs the host app, not the WASM guest, to open a socket or launch `SendUDP.exe`.
- The REST API could later push cut settings into an open project. It is Labs-only and new, so it should not be the primary route.

### Gaps
- The REST API's endpoint list, including whether it can import or create shapes, was not verified. The GitHub docs were not opened.
- Autodesk's "Slicer for Fusion 360" (slicing models into stacked laser layers) was not researched **(from memory, unverified)**.
- No CAD-to-LightBurn bridge for FreeCAD, KiCad or OpenSCAD was researched. An OpenSCAD mailing-list thread about LightBurn export turned up but was not read.
- No Onshape App Store app that exports to LightBurn was found.
