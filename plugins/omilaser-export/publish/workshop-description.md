OmiLaser Export takes the design's laser parts out of SolidCraft and into your laser software. It
adds two entries to **File › Export**: a **LightBurn project (.lbrn2)** with every part in one file,
each role on its own layer with your laser profile's power, speed and passes already set, and a
**Laser SVG (.svg)** in millimetres for any laser software.

![The laser parts of an RC rover exported: red cuts, blue scores, black engraving](images/omilaser-export-landscape.png)

## Every role on its layer

- **Cut** on C02, red: outlines and holes, then cut lines (a living hinge's slits) that are never
  offset for the kerf.
- **Score** on C01, blue: labels, scales, fold and centre lines.
- **Engrave** on C00, black, as a fill: holes in an engraved region stay unburnt.
- **Notes** on the tool layer T1, which LightBurn shows and never cuts, with each sheet's outline.
- **Jig artwork** on C06, cyan, its output off: what an engraving jig engraves on the parts it
  holds, over the jig. Cut the jig, drop the parts in, then turn it on and the jig's layers off.

The layers run engraving first and the outlines last, so parts don't drop out of the sheet before
their holes are cut. A sketch with settings of its own (an engraving test grid's cells) gets a
layer of its own with them.

## Made for OmiLaser

OmiLaser's commands make the laser parts (plates, finger-jointed boxes, gear plates, test pieces)
and keep the laser profile in the design: a 10 W blue diode cutting 3 mm birch plywood to start
with. The exporter finds the parts by their sketches' names (`Deck laser cut`, `Deck laser score`…),
so any part drawn that way exports too. The **kerf** is made up once: in the parts' outlines, or by
LightBurn's kerf offset on the cut layer, never both.

![The same parts in SolidCraft, laid flat](images/laser-parts-in-solidcraft.png)

## Placed for your sheet

In rows on a sheet of your size, 3 mm apart, from the corner where a diode laser's origin is; or
exactly where the design lays the parts flat. A design laid out with OmiLaser's **Layout** is cut
from its sheets: each sheet a group, side by side, and its parts not also where they were made,
so nothing is cut twice. The SVG's width and height are in millimetres and
match its viewBox, so it imports at size anywhere, and its red, blue and black suit K40 Whisperer
as well as LightBurn. Anything it can't place is listed in the file's notes, which LightBurn shows
as the project opens.
