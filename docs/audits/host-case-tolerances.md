# Host cases a sibling's output would pass

A host case expects its model to 0.1 % (`tools/plugin_tests.py`, `TOLERANCE`), and many cases
expect only the body count and the total volume. Where two cases of one entry make models closer
than that, a change that made one build the other's part (a field the script drops, a choice the
entry ignores) passes both. `plugin_tests.py` writes each body's name, volume and box by default,
takes a tolerance per case (`Case.tolerance`), and notes, as it writes the cases, every case whose
expectations hold for what a sibling makes.

Found at `a031805` (batch-2): 60 pairs of cases of one entry with the same body count and total
volumes within 0.2 % of each other. Tightened at `1eee4fe` (batch-2), on the branch `tight-cases`:
the pairs below are those still alike there.

## How they were found

Every plugin's cases at `1eee4fe` were compared as they are: a case passes a sibling when its
expectations hold for what the sibling's case records, unknown when it expects a value the
sibling's case does not record (a reply value, or each body where the sibling has only a total).
Each entry with a pair alike or unknown was then written again, every case of it, into a copy of
its plugin's tests (`make_plugin_tests.py --into <copy> <cases>`), and the generator's notes read:
those are the pairs below. OmiChassis, OmiMold and OmiLaser Export have none; OmiWheels only one
meant to be alike.

Only the cases tightened were written again, named on the command line; no recorded design changed.

## Tightened

| Plugin | Case | Passed what this makes (apart) | Told apart by |
|---|---|---|---|
| OmiPrint | `fastener` | `fastener-print-face` (0.017 %) | the way its hole faces: up, not in a wall (`picks[0].facing`) |
| OmiPrint | `fastener-print-face` | `fastener` (0.017 %), `-inserts`, `-nut-bed`, `-counterbore-bed`, `-counterbore-sacrificial`, `-edit-type` | `type` clearance, facing `side` |
| OmiPrint | `fastener-counterbore-bed` | `-counterbore-sacrificial` (0.0028 %), `-edit-type` (0.0059 %), `-edit-size`, `-nut-bed`, `-inserts`, `-countersink`, `-print-face` | `type`, the counterbore's size (3.6 deep, 6.7 across) and the note on its two bridge layers |
| OmiPrint | `fastener-counterbore-sacrificial` | `-counterbore-bed` (0.0028 %), `-edit-type`, `-edit-size`, `-nut-bed`, `-inserts`, `-countersink`, `-print-face` | `type`, the pan head's counterbore (3.2 deep, 7.2 across) and the note on its solid layer to drill out |
| OmiPrint | `fastener-countersink` | `-nut-slot` (0.020 %), `-edit-size`, `-counterbore-bed`, `-counterbore-sacrificial`, `-edit-type` | `type` |
| OmiPrint | `fastener-nut-bed` | `-inserts` (0.033 %), `-edit-type`, `-counterbore-bed`, `-counterbore-sacrificial`, `-print-face`, `-edit-size`, `fastener` | `type` |
| OmiPrint | `fastener-nut-slot` | `-countersink` (0.020 %), `-edit-size` | `type` |
| OmiPrint | `fastener-pilots`, `fastener-pilot-machine-screw` | each other (0.013 %) | `type`, and the screw each is for (`hole.screw`, PT 3 or M3) |
| OmiPrint | `fastener-slots`, `fastener-thread` | each other (0.082 %) | `type` |
| OmiPrint | `fastener-slot-wall`, `fastener-teardrop` | `fastener-circle` (0.020 %, 0.034 %) and each other (0.054 %) | `type` |
| OmiPrint | `split-steel`, `split-magnets` | each other (0.016 %): the same pieces in the same boxes | the `joint` the reply names |
| OmiGears | `worm-two-starts` | `worm` (0) | each body: their names (`Worm m2 x2 LH half 1`, `x1 RH`); volume and boxes are the same |
| OmiGears | `spur-pair` | `spur-edit-mate` (0) | the reply's `fit`: the P2S's, where the edit keeps the custom fit of the 0.50 spur it edits (the gears are the same, and so is each body, which the case now expects too) |
| OmiDrive | `ujoint-bent` | `ujoint` (0) | each body: the cross's and yoke B's boxes |
| OmiPower | `battery`, `battery-side-exit` | each other (0.087 %) | a tolerance of 1e-5: one body of the same name in the same box, and the reply is the same, wires out of the side walls or not; `battery-side-exit` expects each body too |
| OmiLaser | `laser` | `laser-5w` (no body; both grow outlines 0.05) | the reply's `profile.watts`, 10 |

Host tests after: OmiPrint 68 passed, OmiGears 73, OmiDrive 73, OmiPower 51, OmiLaser 64 (each the
whole suite, through `./build.sh --plugin <id> --test`).

## Left alike on purpose

An edit that makes what a new run makes, and a run that differs only in what plugin test does not
look at: a change could not make one build the other's part, as it is the same part.

- OmiPrint `fastener-user-sketch` and `fastener-component` (0 %): the same nut trap, in a bracket
  that has sketches of the user's own or not; what tells them apart, the sketches left showing,
  OmiPrint's `make_plugin_tests.py` checks as it writes the cases.
- OmiPrint `split-keys` passes what `split-edit-keys` makes (0 %): the recorded glued split keyed
  instead is the keyed split a new run makes. The edit's reply (`edited`) tells it from the new
  run; the new run's reply holds nothing the edit's lacks.
- OmiWheels `hub-clamp` passes what `hub-edit-style` makes (0 %): the recorded pinned hub made a
  clamping hex is the clamping hex a new run makes; the replies differ only in the edit's `edited`.

None of the pairs found points to a plugin building the same thing for different inputs.

## The audit's other pairs, as they are at `1eee4fe`

- Told apart already, by each body or a reply value their cases expect: the other OmiPrint `split`
  pairs, `print-check-best` and `print-check-shelf`, `printer-repaired` and `printer`,
  `fastener-inserts` and `fastener`, and OmiMold `ring-mold-rim` and `ring-mold`.
- Now further apart than the tolerance: OmiGears `spur-edit-rebuilt` and `spur-exact` (0.19 %),
  and `planetary-gearbox-edit` and `planetary-gearbox-two-stages` (0.63 %).
- More than 0.1 % apart, though closer than twice it, so beyond the tolerance: 27 OmiPrint
  `fastener` pairs (0.10 % to 0.20 %), OmiChassis `knuckle-edit-steered` and `knuckle`
  (0.104 %), OmiPower `motor-mount-540-bracket-defaults` and `motor-mount-540-bracket` (0.16 %),
  and the OmiGears spurs above.
