OmiGears makes gears, gear pairs and whole gearboxes in SolidCraft. You fill in a form; it works
out the profiles and builds them with ordinary SolidCraft sketches and features. Every part is a
component of its own, pairs and gearboxes come in mesh and joined so that they turn together,
and everything is drawn so that it can be 3D printed. Its commands sit behind two buttons in the
Model tab's Plugins group: **Gears** and **Gear drives**.

![A planetary set, a herringbone pair, a worm and its wheel, a cycloidal drive, a rack and pinion and a bevel pair](images/omigears-landscape.png)

## What it makes

| Command | What you get |
|---|---|
| Spur, helical, herringbone gear | An involute gear sized by its module, or by 32P, 48P or 64P, and its mate in mesh if you ask for one |
| Internal gear | A ring with its teeth on the inside, and the pinion that runs in it |
| Rack and pinion | A straight rack and its spur pinion |
| Bevel gear | A straight bevel pair at 90°: spherical-involute teeth on turned blanks |
| Hypoid gear | One member of a hypoid pair (an approximation) |
| Worm and worm wheel | A coiled thread and the wheel that meshes with it |
| Cycloidal gear | Clock-style cycloidal teeth and their mate |
| Planetary gear set | A sun, its planets and a ring |
| Planetary gearbox | A whole reducer of one to four stages: housing, sun, planets, carriers, output shaft |
| Gear train | A compound spur reducer on two shafts, between two plates |
| Cycloidal drive and reducer | The lobed disc and pin housing, or the whole reducer with its eccentric and output |
| Timing pulley | GT2, HTD, T, MXL and XL belts, with flanges that print without support |
| Chain sprocket | ISO and ANSI roller chains and bicycle chains |
| Ratchet and pawl, Geneva drive | Mechanisms that go with gears |

![A 12/18/48 planetary set](images/planetary.png)

## Made to be printed

Every form has a **Made by** choice. **3D printing**, the default, takes a little off each tooth
and sizes each hole from your printer profile, the one every Omi plugin reads: its hole
compensation plus the fit the hole needs, snug for a bore on its shaft, sliding for a part that
turns on a pin, press for a bearing's seat (0.35, 0.55 and 0.15 mm on the default Bambu Lab P2S).
OmiPrint's **Printer profile** sets it. **Machining** draws the exact size. Every part marks the
flat face it prints on, so **Send to Slicer** lays it down the way it was drawn to print. Bores can
be round, D, double D, hexagonal, square or keyed, with a hub round them: a 5 mm D bore fits a
NEMA 17 motor as it is. Gearbox parts all print flat, and their pins are holes for steel pins or
screws.

![A one-stage planetary gearbox, its output lifted off](images/planetary-gearbox.png)

## Parts that turn together

Each gear turns on a joint, and the joints are coupled with the right ratio: drive one gear and
its mate follows, drive a gearbox's input and every planet, carrier and the output turn as they
would.

![A herringbone pair in mesh](images/herringbone.png)

## Edit gear

Pick anything OmiGears made and **Edit gear** reopens its form, filled in with the inputs it was
made with. Change them and the gear, the pair or the gearbox changes where it is: features you
added after it are rebuilt on the new gear, and a pair you moved stays where you put it.

## New in 0.51

Every gear previews as you type, herringbone, worm, bevel and hypoid gears too. Each part marks
the face it prints on, printed holes take their fit from the design's printer profile, and teeth
can be sized by a diametral pitch, 32P, 48P or 64P, or by Tamiya's module 0.6, as RC cars' gears
are. Every printed part prints without support on its print face: a printed worm comes in two
halves laid on their cut, and a bevel pinion's back cone leans 45°.

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omigears/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiGears only runs modelling commands on the open
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiGears is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- **OmiGears**: gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omigears#readme). Based on [Gears](https://github.com/bbonsen/solidcraftGearsPlugin) by bbonsen. MIT licensed.
