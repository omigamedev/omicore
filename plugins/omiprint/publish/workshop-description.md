OmiPrint is the 3D-printing toolbox of the Omi plugins. It keeps your printer's profile in the
design, makes the test pieces that tune it, tells you whether a body prints without support, puts
screw holes, heat-set insert pockets and nut traps on any face of any body, each drawn for the way
the part prints so that it needs no support, and cuts a part too big for the bed into pieces that
fit, joined again. Its commands sit behind one button in the Model tab's Plugins group: **Print**.

![A plate with every kind of fastener hole, a bracket before and after the print check, a plate split with a jigsaw edge, and the test pieces, made by OmiPrint](images/omiprint-landscape.png)

## Print check

Pick bodies, or none for every visible one, and Apply: each is checked the way it stands on the
bed, on its print face. Overhangs past your profile's limit, bridges too long, shelves and islands
that start in the air, round holes lying down, downward fillets, walls and floors too thin, gaps
that fuse, and material that starts in mid-air, each with where it is, its value against the limit,
and fixes, best first. **Find the best** way up searches the ways the body could stand and marks
the best as its print face; **Mark the problems** puts a red or yellow sphere on each. The check
changes nothing else.

![A bracket's shelf marked, and the same bracket with a 45° gusset and a teardrop hole](images/print-check.png)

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

## Split

Pick a part too big for the bed and Apply: Split finds the fewest cuts that make every piece fit,
standing on its cut face, or cuts along planes you pick, or in a grid for a plate. The pieces are
joined by printed dowels (the default), steel dowels, filament pins, keys, a sliding dovetail,
jigsaw edges, a screwed lap, magnets or glue, each sized for your printer. Every piece is a
component named by its seams (A1 ↔ A2), chamfered at its cut edges, checked as Print check checks
it and marked to print on its cut face; the reply suggests a glue for your material.

![A chassis plate cut to fit the bed, joined by a jigsaw edge](images/split-plate.png)

![A block split in two, joined by printed dowels](images/split-dowels.png)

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
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiPrint is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- **OmiPrint**: the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omiprint#readme). MIT licensed.
