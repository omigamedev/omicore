OmiWheels makes RC wheels and tracks to 3D print: rims, the TPU tires that fit them, the hex hubs
that drive them and whole track systems, from 1/28 micro crawlers to 1/8 buggies. Each part is a
component, sized for your printer, that prints without supports. Its commands sit behind one
button in the Model tab's Plugins group: **Wheels**.

![A track system, wheels of three classes and two hubs](images/omiwheels-landscape.png)

## Rims

Pick a class, or let the design's scale size the wheel, and Apply.

| Class | Bead seat | Hex |
|---|---|---|
| Touring 26 mm (1/10) | 49.0 mm | 12 mm |
| Crawler 1.9 in (1/10) | 48.3 mm | 12 mm |
| Buggy 2.2 in (1/10) | 55.9 mm | 12 mm |
| Truck 2.8 in (1/10) | 71.1 mm | 12 mm |
| Buggy 3.3 in (1/8) | 83.8 mm | 17 mm |
| Monster 3.8 in (1/8) | 96.5 mm | 17 mm |
| Micro crawler 1.0 in (1/24) | 25.4 mm | 7 mm |

Spoked, holed, solid or dished faces; a pocket for a bought wheel hex with a recess for its nut,
or a slot for an axle's pin; vents; and a beadlock ring screwed to the face, with the screws, nuts
or inserts to buy in the reply. Ask for its tire too, and the rim, tire, insert and ring are placed
together and joined, so the wheel turns as one.

![A crawler wheel with a beadlock ring](images/crawler-wheel.png)

## Tires

The tire's inside follows the rim's lips and bead seats, a little tight so it grips. Slick, ribs,
blocks, chevrons or crawler lugs. Closed and light, with no insert: chambers with pointed roofs
and spokes from soft to firm inside, every wall whole lines; or a printed TPU insert, a hollow for
a foam one, or solid.

![Slick, ribs, blocks, chevrons and crawler lugs](images/treads.png)

## Hubs

Wheel hexes of 7, 12, 14, 17 and 24 mm: pinned, clamping or set-screw, a wheel adaptor from a motor
shaft, or free-turning on a bushing or ball bearings. Pins, nuts and bearings can be bought parts;
by default everything is printed.

![Pinned, clamping, set-screw and free-turning hexes and a wheel adaptor](images/hubs.png)

## Tracks

A whole track system in one Apply: one link, placed round the loop as many times as the track has
links (48 on a 1/10 track 200 mm long), a drive sprocket that goes on the car's wheel hex, an idler
on a slotted tensioner, and road wheels. The sprocket, idler and road wheels turn on joints geared
together at the track's speed.

- **Links**: pinned on 1.75 or 2.85 mm filament, printed pins or steel pins, the holes tight in one
  link and loose in the next; or snap links with no pins at all. Grouser bars, guide horns at the
  edges, and a window for the sprocket's teeth that lets dirt out.
- **Sprocket**: pockets the barrels' size plus 0.5 mm, roller-chain flanks, 8 to 30 teeth; on a
  wheel hex or a cross pin.
- **Wheels**: the idler and the road wheels on printed bushings or ball bearings.
- **One link alone**, to print first and check the fit.

![A track system on printed pins](images/track-set.png)

![Track links: pinned, snap, and their grousers](images/track-links.png)

## Made to print without support

Every part prints in the orientation it is marked with (`body.print_face`): rims on their outer
face, tires on their outer side, hubs on the hex's end, track links on their outer face. Every slope that faces down leans 45°, cross
holes are teardrops, nut pockets have a flat on top, and pockets that open on the bed are bridged.
Holes and fits come from your printer's profile in the design (a Bambu Lab P2S unless OmiPrint has
saved yours).

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omiwheels/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiWheels only runs modelling commands on the open
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiWheels is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- **OmiWheels**: rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omiwheels#readme). MIT licensed.
