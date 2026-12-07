OmiDrive makes the driveline of a printed RC model or robot: shafts, universal joints, couplings,
bearings, adaptors, differentials, gearboxes and axles. Each part is a component, sized for your printer, that prints without
supports in the orientation it marks, and parts that move are joined so they turn and slide. Its
commands sit behind one button in the Model tab's Plugins group: **Drive**.

![A differential, a double universal joint, a telescoping shaft, a jaw coupling, a printed bearing, a pillow block and an adaptor](images/omidrive-landscape.png)

## Shafts

Round, D, double D, hex, square, keyed and splined shafts (SolidCraft's Shaft Spline, with a master
tooth), printed lying on a flat so their layers run along them; stepped shafts of up to six
segments; telescoping pairs, a slip shaft in a hex tube, with the travel and the overlap you ask
for and a slider joint. Chamfered or cross-drilled ends, and a torsion check. Or a bought steel
rod: the reply gives its cut length, the holes to drill and the E-clip grooves to cut.

![Seven profiles and a stepped shaft](images/shafts.png)

## Universal joints

Single and double Cardan joints printed in place, lying on their side with every ear and pin
leaning 45°, or with holes for steel or filament pins. DIN 808 proportions, ears long enough for
the max angle you ask, and the angle the parts allow in the reply. Placed bent and joined in a
closed loop: drive the input and the output speeds up and slows down as cos β / (1 − sin²β cos²γ)
says; a double joint in phase runs at constant speed.

![A double joint bent 40 degrees beside a telescoping shaft](images/driveshaft.png)

## Couplings

Rigid sleeves and clamps, jaw couplings with a TPU spider, Oldham couplings, drive dogs, and the
RC dogbone with its slotted cups and the CVD: each end bored for its own shaft in any profile, held
by set screws or clamp screws, checked for plunge and angle.

![Rigid, clamp, jaw, Oldham, drive dog, dogbone and CVD](images/couplings.png)

## Bearings

Roller and ball bearings printed in place, bushings and thrust washers, and seats for 18 bought
bearings from MR63 to 6900; in pillow blocks, flanges or inserts with holes on the Omi or the toy
building-block grid.

![A printed roller bearing, apart](images/bearing-apart.png)

## Adaptors

Shaft sleeves (a motor's D shaft to a hex), bearing sleeves, ball-stud bosses and spring perches:
one bought part joined to one printed interface.

## Differentials

Open differentials of 2, 3 or 4 bevel spiders and locked spools, a bevel ring at the side and its
pinion or a spur ring at the centre, with dogbone cups, hex or D outdrives. Every gear prints
without supports; drive the pinion and the case turns, drive a side gear and the outdrives turn
opposite ways.

![A differential cut open](images/differential.png)

## Gearboxes

A motor's pinion and spur, idlers and a differential output in split halves or an open frame, the
motor's plate slotted for other pinions, and a slipper clutch with TPU pads and a printed spring.
The reply gives the ratio, the output and top speeds, the torque and the slip torque.

![A gearbox opened, with its slipper clutch](images/gearbox.png)

## Axles

Live and portal beam axles with the differential inside, printed in two halves on their split face
and screwed together; dead beams; driven stub axles for OmiChassis' knuckles. They end in OmiWheels'
wheel hexes and carry lugs for 3- and 4-link suspensions or a panhard bar.

![A portal axle](images/axle-portal.png)

## Edit part

Pick any part OmiDrive made, a spider of a differential or an idler of a gearbox too, and **Edit
part** reopens the form that made it, filled in with the inputs it was made with. Change them and
the parts change where they are: features you added to them keep what they refer to, the joints,
couplings and rigid groups are made again, and each joint you turned is turned as far again.

Everything is printed by default; wherever a bought part could go, the form offers it and the reply
lists what to buy.

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omidrive/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiDrive only runs modelling commands on the open
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiDrive is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- **OmiDrive**: shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omidrive#readme). MIT licensed.
