# Host cases a sibling's output would pass

A host case expects its model to 0.1 % (`tools/plugin_tests.py`, `TOLERANCE`), and most cases
expect only the body count and the total volume. Where two cases of one entry make models closer
than that, a change that made one build the other's part (a field the script drops, a choice the
entry ignores) passes both. `plugin_tests.py` now writes each body's name, volume and box by
default, takes a tolerance per case (`Case.tolerance`), and notes, as it writes the cases, every
case whose expectations hold for what a sibling makes. None of the cases has been regenerated
yet: tighten these once the branches regenerating their plugins' cases have landed.

Found at `b25ec84` (batch-2): 60 pairs of cases of one entry with the same body count and total
volumes within 0.2 % of each other. The pairs with their volumes come from the cases as they are;
what per-body expectations change was measured by writing the cases of OmiPrint, and those of the
pairs below of OmiGears, OmiDrive and OmiMold, with the new generator into scratch folders
(`make_plugin_tests.py --into`).

## The review's pairs

| Plugin | Cases | Apart | With each body expected |
|---|---|---|---|
| OmiPrint | `fastener-counterbore-sacrificial`, `fastener-counterbore-bed` | 0.0028 % | still alike: one body, the plate, in the same box; needs a tolerance under 2.8e-5, or a reply value |
| OmiPrint | `split-keys`, `split-apart` | 0.0020 % | told apart: the pieces' boxes |
| OmiGears | `worm-two-starts`, `worm` | 0 | told apart: the body's name (`Worm m2 x2 LH`, `x1 RH`); volume and box are the same |
| OmiDrive | `ujoint-bent`, `ujoint` | 0 | told apart: the cross's and yoke B's boxes |

## Still alike with each body expected: to tighten

Each case below passes what the cases after it make. A tolerance of 1e-5 parts every one of them
(the closest is 2.8e-5 apart), or a value of the reply that differs between them.

| OmiPrint case | Passes what these make (how far apart) |
|---|---|
| `fastener` | `fastener-print-face` (0.017 %) |
| `fastener-counterbore-bed` | `-counterbore-sacrificial` (0.0028 %), `-nut-bed` (0.039 %), `-inserts` (0.072 %), `-countersink` (0.088 %), `-print-face` (0.092 %) |
| `fastener-counterbore-sacrificial` | `-counterbore-bed` (0.0028 %), `-nut-bed` (0.042 %), `-inserts` (0.075 %), `-countersink` (0.086 %), `-print-face` (0.095 %) |
| `fastener-countersink` | `-nut-slot` (0.020 %), `-counterbore-sacrificial` (0.086 %), `-counterbore-bed` (0.089 %) |
| `fastener-nut-bed` | `-inserts` (0.033 %), `-counterbore-bed` (0.039 %), `-counterbore-sacrificial` (0.042 %), `-print-face` (0.053 %), `fastener` (0.069 %) |
| `fastener-nut-slot` | `-countersink` (0.020 %) |
| `fastener-pilots` | `-pilot-machine-screw` (0.013 %) |
| `fastener-pilot-machine-screw` | `-pilots` (0.013 %) |
| `fastener-print-face` | `fastener` (0.017 %), `-inserts` (0.020 %), `-nut-bed` (0.053 %), `-counterbore-bed` (0.092 %), `-counterbore-sacrificial` (0.095 %) |
| `fastener-slot-wall` | `-circle` (0.020 %), `-teardrop` (0.054 %) |
| `fastener-teardrop` | `-circle` (0.034 %), `-slot-wall` (0.054 %) |
| `fastener-slots` | `-thread` (0.082 %) |
| `fastener-thread` | `-slots` (0.082 %) |
| `split-steel` | `split-magnets` (0.016 %): the pieces' boxes are the same |
| `split-magnets` | `split-steel` (0.016 %) |

## The other pairs: told apart once regenerated, or already

- Once each body is expected (measured): the other nine OmiPrint `split` pairs (eight of
  `split-dovetail`, `-keys`, `-apart`, `-steel` and `-magnets` with each other, 0.015 % to
  0.057 %, and `split-jigsaw` with `split-lap`, 0.024 %), and OmiGears `spur-edit-rebuilt` with
  `spur-exact` (0.013 %).
- By a reply value they expect now: OmiPrint `print-check-best` and `print-check-shelf` (the same
  shelf; `passed` differs), `printer-repaired` and `printer` (no body; the profile differs),
  `fastener-inserts` and `fastener` (0.037 %; `type`, `holes`), and OmiMold `ring-mold-rim` and
  `ring-mold` (0.055 %; the faces they print on).
- The same model by design: OmiGears `spur-edit-mate` and `spur-pair` (0 %). The edit's reply
  (`edited`) tells it from the pair, but `spur-pair` passes what the edit makes. OmiPrint
  `fastener-user-sketch` and `fastener-component` (0 %): the same nut trap, in a bracket that has
  sketches of the user's own or not; what tells them apart, the sketches left showing, OmiPrint's
  `make_plugin_tests.py` checks as it writes the cases, since plugin test does not look at it.
- More than 0.1 % apart, so beyond the tolerance, though closer than twice it: OmiGears
  `planetary-gearbox-edit` and `planetary-gearbox-two-stages` (0.107 %), and 19 more OmiPrint
  `fastener` pairs (0.11 % to 0.20 %), which a tolerance of 1e-5 for those cases keeps apart.
