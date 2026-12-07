# OmiMold: a SolidCraft plugin

Molds to 3D print, for casting resin and rubber. OmiMold builds a rigid mold in two to four pieces
round any body in the design, a box to pour silicone round a printed master, or a ring mold for a
tire, and checks a part against the mold it will be cast in. Every printed piece prints without
supports. Its commands sit behind one button, **Mold**, in the Plugins group on the Model tab, and
in the Plugins menu:

| Entry | What it makes |
|---|---|
| `mold` | **Two-part mold**: a printed mold round a body you pick, in two, three or four pieces, with registration keys, a sprue with a pour cup, a runner, vents, clamp screws with nut traps, and pry slots |
| `mold-box` | **Mold box for silicone**: a printed frame and floor, or laser-cut plates, round a printed master, for a one-part, a cut or a two-part silicone mold, with the silicone's volume and what to mix |
| `ring-mold` | **Ring mold for tires**: a core, a base and a lid, or a ring of two to four sectors, round a tire you pick or one drawn from its sizes |
| `mold-check` | **Mold check**: reads a part against its pull and its casting material, and ranks what would stop it filling or coming out: undercuts, draft, air traps, thin and thick sections, the mold's walls, support, and the material pairing |
| `edit` | **Edit part**: opens the form that made a mold, a mold box or a ring mold whose piece you pick, filled in, and changes it where it is, round the same part ([Editing a part](#editing-a-part)) |

![A two-part mold for an RC steering arm, opened: the cone keys, the sprue and the runner in the bottom half, the pour cup, vent and screw counterbores in the top](images/omimold-landscape.png)

Everything OmiMold makes is ordinary SolidCraft modelling: each piece is a block, cut by a copy of
the part grown by the material's shrinkage, then sketches cut or joined to it (keys, sockets,
sprue, vents, screw holes), each named after the piece ("Steering arm mold top keys"). The part
itself does not change. A run is a single undo step. The plugin needs no file, network or settings
access. The pictures here are SolidCraft's own renders of what OmiMold made.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiMold's version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omimold-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omimold/releases/latest). In SolidCraft (desktop),
open **Preferences > Plugins > Install plugin…** and pick it. The review lists the SolidCraft
commands it may use (sketches, extrudes, revolves, cones, spheres, boolean combines, moves and
scales of bodies, finger joints, components, the design's parameters and print faces, and the
model's meshes, faces and point tests it reads); it asks for no file or network access. OmiMold's
plugin id is `omimold`, so its commands are `omimold.mold`, `omimold.mold-box`,
`omimold.ring-mold`, `omimold.mold-check` and `omimold.edit`.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omimold](https://github.com/omigamedev/omimold). A newer one shows
**Update to …** on the plugin's card in **Preferences > Plugins**.

## Two-part molds

Click the body to cast (an Omi part, a tire, a figure, any closed solid) and Apply. The mold is
built round the body where it is, as one component per piece: **<part> mold top** and **<part>
mold bottom**, or with **Pieces** at three or four, a half split again across the part (**top
left**, **top right**…) so that each side pulls sideways off a casting that would catch.

Each piece is a block: the cavity, then **Wall round the cavity** (6 mm) on every side, above and
below, then a flange outside it that holds the keys and the screws. **Cavity clearance** grows the
cavity on every face: 0.3 to 0.4 mm for each coat of XTC-3D you brush into a printed mold, so a
sealed mold still casts the part's size. The reply gives the mold's size, the cavity's volume, how
much to pour and mix, the pairing of the casting with the mold's plastic, and safety notes.

**Placement**: the pieces assembled round the part as they are cast, opened apart along the pull
with the part between them, or laid out as they print.

![The two halves laid out to print, parting faces up: the sockets and the cavity in the top, the keys, the runner and the sprue in the bottom](images/two-part-mold.png)

### Pull and parting

The **pull** is the way the halves come off the casting: the top pulls one way, the bottom the
other. **Automatic** tries X, Y and Z, parts the part where it is widest along each, and takes the
axis that leaves the least undercut, the shortest of those that tie; the reply lists the undercut
along each. Or pull along X, Y or Z, or square to a flat face you pick (along a round face's axis).

The **parting** is a plane square to the pull:

- **At the silhouette** (the default): where the part is widest, so neither half catches on it.
- **The silhouette, moved**: by a distance you give, to keep the seam off a face that shows.
- **Through a picked face**: in the plane of a flat face of the part, such as its flat back. The
  face must be square to the pull, and across the part, not at its end.

A face of the top half that faces down, or of the bottom half that faces up, is an undercut: the
half catches on it. The reply gives each half's undercut in mm²; **Mold check** shows where.

### Registration keys

Keys on the bottom's parting face seat in sockets in the top's, so the pieces go together one way:

- **Cones** (the default): 45° cones, which print without support and seat themselves.
- **Hemispheres**: half balls and cups.
- **A rim round the cavity**: a ridge all round it and a groove in the top, which lines the halves
  up and seals the seam. Two pieces only.

![Four pieces laid out to print, hemisphere keys on the parting faces and across the splits](images/four-part-mold.png)

**Keys** sets how many (3 to 8, 4 by default), spaced unevenly round the cavity so the mold closes
one way only; **Key size** their diameter (6 mm). A split half gets keys across its split too. A
socket is wider than its key by the printer profile's snug fit (0.15 mm on the diameter by
default), on top of its hole compensation (0.2); **Key clearance** gives another fit instead.

### Sprue, vents and filling

- **From the bottom** (the default): the sprue runs down beside the cavity and a teardrop runner
  takes the resin to the cavity's lowest point, so it rises and pushes the air out ahead of it.
  **Sprue length** (40 mm) is how high the pour cup stands over that point: the head of resin
  that pushes it into every corner. The mold is made at least that tall.
- **From the top**: the sprue drops straight into the cavity's highest point. A shorter mold; pour
  slowly down the side of the cup.

The **pour cup** is a cone over the sprue (10 mm) whose sides lean no more than the printer's
overhang limit, so it prints on the bed; over a top fill's cavity it stays in the roof, a
millimetre clear of the cavity. **Vents** (1.5 mm) go up from every place air would be trapped,
found on the part's mesh (**At every high point**), from the highest point only, or none. The mold
is full when resin shows in every vent.

Each vent, and a top fill's sprue, reaches down only to the high point it opens on, half a
millimetre into it, so beside a fin or a peak narrower than itself the mold stays whole. A sprue,
cup or vent across the split of a three- or four-piece mold is cut in both pieces, and a bottom
fill's sprue is cut through a rim key's ridge. A high point below the parting is a pocket the
bottom piece closes over: the reply says where, to drill a vent up from it.

### Clamping

- **M3 or M4 screws** (M3 by default): socket head screws through the flange every 40 mm at most
  (**Screw spacing**), between the keys. The hole is the screw's size plus the printer's loose fit
  and hole compensation (3.75 mm for M3 by default), with a counterbore for the head in the top
  and a nut trap in the bottom. Both open on the bed as the pieces print, so each is carried over
  by bridge layers that step from its outline to the screw's hole (a hanging hole), and its depth
  ends on the layer grid.
- **Spring clamps**: no holes; clamp or vice across the parting line.
- **None**: tape or rubber bands.

**Pry slots** notch the parting line at the ends, for a screwdriver to open the cured mold.

## Casting materials

The material sets the shrinkage made up, the draft a rigid mold needs, the mass to mix, the release
and the warnings. The table is Smooth-On's, from each product's technical bulletin:

| Material | Kind | Mix | Pot life | Demold | Hardness | Shrinkage |
|---|---|---|---|---|---|---|
| Mold Star 15 Slow | platinum silicone | 1A:1B by volume | 50 min | 4 h | 15A | < 0.1 % |
| Dragon Skin 10 Medium | platinum silicone | 1A:1B by volume | 20 min | 5 h | 10A | < 0.1 % |
| Dragon Skin 20 | platinum silicone | 1A:1B by volume | 25 min | 4 h | 20A | < 0.1 % |
| Dragon Skin 30 | platinum silicone | 1A:1B by volume | 45 min | 16 h | 30A | < 0.1 % |
| OOMOO 30 | tin silicone | 1A:1B by volume | 30 min | 6 h | 30A | 0.25 % |
| VytaFlex 20 | urethane rubber | 1A:1B by volume | 30 min | 16 h | 20A | < 0.1 % |
| VytaFlex 30 | urethane rubber | 1A:1B by volume | 30 min | 16 h | 30A | < 0.1 % |
| VytaFlex 40 | urethane rubber | 1A:1B by volume | 30 min | 16 h | 40A | < 0.1 % |
| VytaFlex 60 | urethane rubber | 1A:1B by volume | 60 min | 16 h | 60A | < 0.1 % |
| Smooth-Cast 300 | urethane plastic | 1A:1B by volume | 3 min | 10 min | 70D | 1 % |
| Smooth-Cast 305 | urethane plastic | 1A:1B by volume | 7 min | 30 min | 70D | 0.65 % |
| Smooth-Cast 325 | urethane plastic | 1A:1B by volume | 2.5 min | 10 min | 72D | 1 % |
| EpoxAcast 690 | casting epoxy | by weight only | 5 h | 24 h | 80D | 0.2 % |

**Custom: from its sheet** takes any other material's density, shrinkage, mix by weight and pot
life. The reply's mix gives grams of each part for the volume poured, 10 % over for the cup and the
stick, and the pairing: how the casting goes with the mold it is cast in. Urethane bonds to
printed plastic unless it is released: brush the release on every pour (Universal Mold Release or
Ease Release 200), with shellac or PVA under it on a print. Platinum silicone does not cure against
tin silicone, and some printed resins inhibit it too: the reply asks for a test patch where the
makers do. A section thicker than a material may be poured at once (EpoxAcast 690: 9.5 mm) is a
warning: it overheats as it cures.

### Shrinkage

A material that shrinks as it cures comes out small: Smooth-Cast 300's 1 % takes 0.5 mm off a
50 mm part. **Make up the shrinkage** (on) grows the cavity by 1 / (1 − s) about the part's
middle (a scale of 1.0101 for 1 %), so the casting comes out the part's size; the reply gives the
scale. Rubbers and silicones shrink too little to matter.

## Printing the pieces

Every piece prints with its parting face up, and is marked to print on that face: the bottom as it
lies, the top turned over. A cavity with no undercut along the pull is then a bowl, which prints
without support, and every key, socket, sprue and vent opens upwards. The pour cup leans no more
than the overhang limit; the runner is a teardrop, its point up; the screws' counterbores and nut
traps, which open on the bed, are carried over on bridge layers. The reply gives each piece's
print orientation.

The printer profile is the design's own: OmiPrint's **Printer profile** writes it as `print_*`
parameters (hole compensation, the fits, the overhang limit, the layer height, the plastic), and a
design without them takes the defaults (0.2 mm compensation, 0.2 mm layers, PETG). Print the pieces
with 3 or more walls and 20 % infill or more, so the mold stays flat under the clamps; seal and
release them before the first pour.

## Mold boxes for silicone

Click a printed master and Apply: OmiMold builds the box to pour silicone round it, and models the
silicone itself (**Model the silicone**), so the reply can give its volume (the box less the
master and the posts) and what to mix:

- **One-part, open face**: the master stands on the floor on its flat face, silicone over it; the
  mold opens on that face and you pour into it from there.
- **One pour, cut open** (the default): the master hangs on its sprue post over the floor, with
  silicone all round. Once cured, the block is cut open along a zigzag (**Cut depth**: 3 to 4 mm)
  to take the master out. **Master held** on its sprue alone, or on the sprue and a thin vent pin
  to every other low point: the pour channel and the vents once the mold is turned over.
- **Two-part, with keys**: a printed parting block holds the master's lower half for the first
  pour, with pits that become the keys, and pour rods up from the master's high points. Then the
  block comes out and the second half is poured against the first. The block's pocket takes the
  printer's snug fit round the master. The block is rigid, so the box parts where nothing of the
  master below the parting faces up to lock it, off the widest section if need be; a master that
  faces up under any parting (a post on a thin base) is refused: turn it over, or cut it open.

![A two-part mold box, its walls set aside: the floor, the parting block holding the master's shoulders, its key pits, and the pour rod up from its head](images/mold-box.png)

**Silicone over the top**, **round the sides** and **under the master** are 13 mm each, Smooth-On's
½ in, and 10 mm at least: thinner walls bulge when the mold is filled. The walls are a printed
frame standing in a groove of a printed floor, with the printer's sliding fit between them; the
frame stands that fit's room further out round the sides, and the silicone, its volume and the
box's inside in the reply fill the frame as it is built.

### Laser-cut walls

**Walls: Laser-cut sheet** makes five plates (the floor and four walls) joined by finger joints,
laid out flat for OmiLaser to cut, from 3 mm plywood or MDF: **Wall** is the sheet's thickness (2 mm
at least), **Finger pairs a joint** how many fingers and slots join each pair of plates.

![The plates of a one-part box laid flat for a laser, the master on the floor](images/mold-box-laser.png)

## Tire ring molds

A ring mold casts a tire in urethane rubber, standing with its axis up. Pick the tire (a tire from
OmiWheels' **Tire**, or any round body whose axis lies along X, Y or Z), or draw one from its
sizes: outside diameter, width, inside diameter, shoulder radius and V grooves round the tread
(85 × 35 on a 56 mm seat by default, a 1/10 buggy tire).

- **Split at the equator** (the default): a base and a lid that meet half way across the tread,
  for treads whose lugs cross the middle.
- **Two, three or four sectors**: the tread in a ring of sectors between the base and the lid, each
  pulled outwards, so lugs that stop short of the middle come free. Three is the usual for crawler
  lugs.

What faces against a piece's pull catches the casting as it comes off: grooves round the tread,
whose flanks face up in the base's half and down in the lid's, or lugs short of the split. The
reply gives each piece's undercut. A rubber stretches out of shallow ones, with a warning that names
the split that frees them; a rigid casting can't, and is refused, naming that split.

The **core** forms the tire's inside: a printed core as wide as the tire's beads, one of the
diameter you give, or your printed rim, picked, which the tire is cast straight onto. Pins in the
base and the lid centre the core, in a hole in each end of it, or for a narrow tire one hole through
it, the pins stopping short of each other; cone keys line the base, the lid and the sectors up, with
the printer's snug fit in their sockets. The lid has a pour gate (8 mm) with a cup, and a ring of
vents (8 of 1.5 mm) over the tire's top, each cut down only half a millimetre into the casting
under its middle, as the two-part mold's are, so the lid stays whole beside the tire. The cast tire
is solid: whatever the picked tire has inside (an insert's hollow) the casting fills, and the pour
counts it.

![A ring mold opened: the base with its keys round the cast tire, the lid with its pour cup and vents, and the core lifted](images/ring-mold.png)

![The tread in three sectors drawn outwards](images/ring-mold-sectors.png)

Every piece prints without support: the base as it lies and the lid turned over, each a bowl; the
sectors standing on their feet, the tread on their walls; the core on its end.

## The mold check

**Mold check** reads a part against the mold it will be cast in and changes nothing. Pick the part
(or the master a silicone mold is poured round), the mold (rigid printed pieces, or silicone), the
pull and parting as for **Two-part mold**, and the casting material. It finds:

- **Undercuts**: each region of faces that catches a half as it pulls, its area and worst angle,
  and the fixes that help: the parting moved past it (by how much, from the widest section), the
  axis that pulls clear, a draft, a split half, or silicone.
- **Draft** below the material's least, on the faces along the pull: 1° for rigid castings
  (urethane plastic, epoxy) in a rigid mold, 3° better; none for rubbers, or in silicone.
  **Least draft** sets another.
- **Air traps**: each high point of the cavity, those below the parting that the bottom piece
  closes over, and flat ceilings that hold a skin of air.
- **Sections** too thin for the material to fill, or too thick to pour at once.
- **Sharp inside corners**, which hold bubbles and tear silicone.
- **The pairing** of the casting with the mold's plastic or silicone, and of the silicone with the
  master: release, sealing, test patches, heat and pot life.

**Check the mold's pieces too** and pick them (up to 8): the check then also finds high points with
no vent over them, places where the mold's wall round the cavity is thinner than **Thinnest mold
wall** (3 mm printed, 10 mm of silicone), told from the sprues and vents that open through it, and
whether each printed piece prints without support lying on one of its faces, and has a print face.

The reply ranks what it found: errors first, then warnings and notes, the largest first. Each says
where it is (a point on it and its box), its value against the limit, and its fixes, best first.
SolidCraft's own **Inspect > Draft Analysis** colours the same undercuts on the part: the reply
gives the pull and the angle to set it to (a check only reads the design, so it cannot turn the
analysis on itself).

## Editing a part

Every mold, mold box and ring mold keeps the inputs it was made with in the design, the part,
master, tire or rim it was picked round among them. **Edit part** (`omimold.edit`, under **Mold**)
asks you to pick one of its pieces (a body or a face), and opens the form that made it, filled in:
change any input and **Apply**, and the mold changes where it is. The check makes nothing, so it
has nothing to edit: run it again.

- **Round the same part.** The form opens without the part picked (SolidCraft checks a pick
  against the design as it is now): leave it empty and the mold is made round the part it was
  made round, under whatever name you have given it since; pick another to mold it instead. A mold
  never changes the part itself: each piece is cut by a copy of it, so an edit changes only the
  pieces.
- **In place.** A piece whose steps stay of the same kinds keeps its component, its sketches and
  its features, which take the new inputs (a thicker wall, a wider clearance, another material's
  shrinkage), so features you added to it afterwards keep what they refer to. A piece that now
  takes other steps (other keys, a sprue from the top) keeps its component and is built again in
  it. A piece the inputs no longer make (a split half joined again) goes with its component, and
  one they add is made. The reply says `"edited": "in place"` or `"rebuilt"`; `failing` lists any
  later feature of yours that no longer computes.
- **Your names stay.** Names follow the new inputs, except names you gave.
- **Scripts** edit a mold by running its command with `op`, the record's key that the Edit form
  fills in, and only the inputs that change: `omimold.mold {"op": "1", "wall": 8}`. The rest come
  from the record. An input shown only for some choice needs that choice given with it, as
  SolidCraft 0.54 drops it otherwise: `omimold.ring-mold {"op": "1", "source": "numbers", "width":
  30}`. An input the mold as made would not read is refused, with the field to give with it.
- The records live in the design: they are there after it is saved and opened again, they follow
  **Undo**, and a design opened without OmiMold keeps them as they are.

## The Omi plugins

OmiMold is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| **OmiMold** | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiMold is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omimold/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omimold
cd omimold
./build.sh          # builds omimold-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
