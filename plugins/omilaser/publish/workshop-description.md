OmiLaser makes parts to cut and engrave from sheet on a laser, a blue diode (5 to 40 W) by
default: the laser profile and the test pieces that tune it, plates and boxes, gears in laminated
stacks, jigs for engraving printed parts in batches, and layouts of parts on a sheet. Every outline
is grown for the kerf, so parts fit straight off the laser. Its commands sit behind one button in
the Model tab's Plugins group: **Laser**.

![A finger-jointed box for a battery, assembled, its panels laid flat in front of it as they are cut](images/omilaser-landscape.png)

## The laser profile and test pieces

Your laser, its kerf, the sheet and the power and speed of each role, saved in the design as
`laser_*` parameters, the defaults xTool's for a 10 W diode in 3 mm birch plywood. Test pieces
measure what your machine wants: a kerf comb with a vernier, a fit ladder, a hole gauge, a
finger-joint pair and an engraving grid.

## Plates and boxes

Grid plates whose holes match the printed Omi parts, decks with a servo's cut-out and strap slots,
gaskets and pads following a face, and trim templates for Lexan bodies (never lasered). Boxes with
finger, tab-and-slot or T-slot joints and captive nuts; lift-off, sliding or living-hinge lids.

## Gears from sheet

Spur gears, internal rings and racks with OmiGears' involute teeth, cut as a stack of layers glued
on alignment pins. The flanks are grown half a kerf as true involutes, so a laser gear meshes with
a printed one of the same module. Stack the layers straight, step them towards a helical or a
herringbone gear (each layer turned t · tan β / r), or put a second gear of other teeth on top: a
compound gear. Bores round, D, hex or keyed, and pins, each with a press, snug or sliding fit.

![A stepped helical gear of five layers on two pins](images/laminated-gear.png)

## Engraving jigs

Pick a printed part, or the face it lies on: its footprint is cut as rows by columns of pockets, so
the parts sit on the bed at known places, every engraved face at one height. Beside the jig, its
artwork: serial numbers A1, A2…, a text, or a sketch's curves on each part, with two crosshairs for
LightBurn's Print and Cut or four dots for its camera.

![An engraving jig of six pockets with its crosshairs, a printed tag in each](images/engrave-jig.png)

## Layouts and LightBurn

Lay the design's laser parts flat on sheets of your size, a gap apart, on as many sheets as they
take: the reply lists what didn't fit. Every part keeps its cut, score and engrave sketches named by
role, for OmiLaser Export to write a LightBurn project; and SolidCraft's own Export Flat Pattern as
DXF takes OmiLaser's LightBurn DXF profile, each role on a LightBurn layer of its own.

![A 300 x 200 sheet holding a gear stack's layers and a grid plate](images/layout.png)

**Never on a laser:** PVC and vinyl, artificial leather, ABS, polycarbonate, HDPE, PTFE, foams,
fibreglass, coated carbon fibre and neoprene. A blue diode won't cut or mark clear, blue or white
acrylic, or white and clear filament.
