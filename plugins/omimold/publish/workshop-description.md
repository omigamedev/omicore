OmiMold makes molds to 3D print, for casting resin and rubber: a rigid mold in two to four pieces
round any body in the design, a box to pour silicone round a printed master, and a ring mold for a
tire. Every printed piece prints without supports, parting face up. A fourth command checks a part
against the mold it will be cast in. They sit behind one button in the Model tab's Plugins group:
**Mold**.

![A two-part mold for an RC steering arm, opened: its keys, sprue and runner](images/omimold-landscape.png)

## Two-part molds

Click the body to cast and Apply. The mold opens along the axis with the least undercut, or the
one you give, and parts where the part is widest, or where you say.

- **Two, three or four pieces:** a top and a bottom, or a half split again across the part for a
  casting that would catch.
- **Registration keys:** 45° cones, hemispheres, or a rim round the cavity that seals the seam;
  the sockets take your printer's snug fit.
- **Filling:** from the bottom, through a teardrop runner to the cavity's lowest point, under a
  40 mm head, or straight in at the top; a pour cup that prints on the bed; a vent at every high
  point the mesh shows.
- **Clamping:** M3 or M4 screws through the flange with counterbores and nut traps on bridge
  layers, or spring clamps; pry slots to open it.
- **Shrinkage made up:** the cavity grows by 1 / (1 − s) for the casting material.

![A four-part mold laid out to print](images/four-part-mold.png)

## Mold boxes for silicone

A printed frame and floor, or five finger-jointed plates for a laser, round a printed master: open
faced, cut open along a zigzag, or two-part with keys and pour rods. The reply gives the silicone's
volume, the box less the master, and what to mix.

![A two-part mold box, its walls set aside from the parting block and the master](images/mold-box.png)

## Tire ring molds

A core, a base and a lid, or a ring of two to four sectors that pulls off crawler lugs, round a tire
you pick (an OmiWheels tire) or one drawn from its sizes; a pour gate, a ring of vents, and your
rim as the core if you like.

![A ring mold opened round its tire](images/ring-mold.png)

## Materials and the mold check

Thirteen Smooth-On materials, from Mold Star and Dragon Skin to VytaFlex, Smooth-Cast and
EpoxAcast, or any other from its sheet: what to mix by weight, the release each needs against PLA,
PETG, resin or silicone, and what to watch. **Mold check** ranks undercuts, draft, air traps, thin
and thick sections, thin mold walls, unvented high points, pieces that need support, and the
pairings, each with where it is and how to fix it.

## Edit part

Pick a piece of any mold, mold box or ring mold OmiMold made and **Edit part** reopens the form that
made it, filled in with the inputs it was made with. Change them and the mold changes where it is,
round the same part: features you added to its pieces keep what they refer to, and the part itself
is never touched.

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omimold/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiMold only runs modelling commands on the open
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiMold is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- **OmiMold**: molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omimold#readme). MIT licensed.
