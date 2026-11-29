OmiPrint is the 3D-printing toolbox of the Omi plugins. It keeps your printer's profile in the
design, makes the test pieces that tune it, and puts screw holes, heat-set insert pockets and nut
traps on any face of any body, each drawn for the way the part prints so that it needs no
support. Its commands sit behind one button in the Model tab's Plugins group: **Print**.

![A plate with every kind of hole OmiPrint makes](images/omiprint-landscape.png)

## Fastener holes

Click the faces where the holes go, choose what each is for, and Apply.

| Hole | What you get |
|---|---|
| Clearance | ISO 273 close, normal or loose, with a bevel that leads the screw in |
| Counterbore | For socket, button and pan heads, the head sunk below the face |
| Countersink | 90°, for ISO 10642 and ISO 7046 heads, flush |
| Heat-set insert | CNC Kitchen's and Ruthex's M2 to M6 inserts, or your own from its datasheet |
| Nut trap | Hex, thin, nylon-insert and square nuts, pressed in from the face or slid in from the side |
| Self-tapping pilot | EJOT PT screws sized for your material, or a machine screw driven straight in |
| Printed thread | M6 to M12, upright, with a start chamfer |
| Slot | For a screw to slide and adjust |

One hole at each pick, or a grid or a circle of them, as SolidCraft's own patterns. The reply lists
the hardware to buy, the soldering iron's temperature for inserts in your material, and the torque
the joint holds.

## Made to print without support

Every hole is sized with your printer's hole compensation and drawn for its body's print
orientation, Z up or the face the body is marked to print on:

- in a wall, round holes become teardrops, and a nut pocket gets a flat on top;
- over a pocket that opens on the bed, the screw hole goes on through bridge layers that close the
  pocket to a slot, a square, then an octagon;
- a blind end facing the bed is a 90° cone, and holes on the bed get a chamfer against elephant's
  foot.

![Pockets that open on the bed, carried on bridge layers](images/fastener-holes-from-below.png)

## The printer profile and its test pieces

The profile (nozzle, layers, hole compensation, fits, overhang and bridge limits, print-in-place
gaps, material) is stored in the design as parameters every Omi plugin reads; it starts as a Bambu
Lab P2S with a 0.4 mm nozzle. Its form opens with the design's values. Its test pieces, a hole
ladder, a press-fit ladder, an overhang fan, a bridge ladder and a print-in-place gap card, are laid
out on the bed: print them and save what printed well.

![The test pieces on the bed](images/test-pieces.png)

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omiprint/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiPrint only runs modelling commands on the open
design: it asks for no file or network access.

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omiprint#readme). MIT licensed.
