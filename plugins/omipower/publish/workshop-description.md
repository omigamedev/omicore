OmiPower makes the printed parts that hold the bought electrical parts of an RC model or a robot:
battery holders whose contacts are sized to your metal parts, motor and servo mounts sized from the
makers' drawings, and trays and boxes for packs and electronics. You fill in a form; it works the
part out and builds it with ordinary SolidCraft sketches and features. Every part is a component of
its own that prints without supports on its marked face, and carries holes on the building-block
grid so it pins or screws to anything. Its commands sit behind two buttons in the Model tab's
Plugins group: **Power** and **Mounts**.

![Battery holders, a motor bracket and a servo mount](images/omipower-landscape.png)

## What it makes

| Command | What you get |
|---|---|
| Battery holder | AA, AAA, C, D, 9V, 14500, 16340/CR123A, 18650 (flat, button, protected or any), 21700, CR2032 or your own cell, in series and parallel, side by side or end to end |
| Tray or box | 2S LiPo (standard, shorty, low profile), NiMH stick, ESC or receiver: a tray with rails and strap slots, or a box with a slide lid |
| Motor mount | N20, 130 to 775 cans, Pololu 25D and 37D, TT, brushless inrunners and outrunners, on a face plate, an L-bracket or a clamp |
| Servo mount | Micro and standard servos on posts or through an L-bracket, with a printed spline horn or a plate for a bought horn |

## Contacts sized to your metal, springs that are checked

Give the width, height and thickness of your contact plates: each sits in a slot 0.1 mm thicker
than the metal. A spring printed with the holder presses each cell by default; a bought coil or
leaf spring is an option. **The spring check** makes sure the travel covers the cells' spread in
length and still presses the shortest: AA need 1.5 mm, an 18650 slot for flat tops to protected
cells 6.8 mm, which only a long coil spring gives. Side-by-side cells in series get their bridging
contacts at alternate ends, and the reply lists every plate to cut or buy.

![Holders for AAA in line, 18650 in 2S2P, 9V blocks, coin cells and a C cell](images/battery-kinds.png)

## Mounts from the makers' drawings

A motor's face is bolted through slots that let it slide towards its gear, and **the screw-depth
check** keeps its screws within the drawing's usable length: a 3 mm plate on an RS-540 takes
M3 × 8 at most, a Pololu 37D's holes are only 3 deep. Show the motor or the servo beside the mount,
as a reference body, to see the fit.

![An RS-540 on an L-bracket](images/motor-bracket.png)

## Made to be printed

Every part prints in its marked orientation without supports: holes lying flat are teardrops, lips
and lid grooves stay within your printer's overhang limit, and edges on the bed are chamfered. Fits,
walls and gaps come from the shared printer profile, and the grid follows the model's scale (or the
8 mm grid of building-block toys).

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omipower/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiPower only runs modelling commands on the open
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiPower is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- **OmiPower**: battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omipower#readme). MIT licensed.
