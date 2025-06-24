# Changelog

## 0.2.0

- Hoppers, with the fold of every corner, in one piece or four sides.
- Roof flashings: a collar cut to the pitch and a plate with its hole.
- Rectangular radius elbows as cheeks and wrappers, with Pittsburgh corners.
- Springback worked out from the material, and the angle to bend to.
- Jobs in inches printed in fractions, and drawn as DXF in inches.
- JSON export of every piece and its geometry.
- Elbow gores cut from one strip, turned end for end.
- `format` prints a reference job with every kind of part and field.
- `table` prints the layout figures: true lengths, stations, folds and brake settings.
- Parts in either hand or both.
- Drawings compensated for the kerf, with overall dimensions and a title block.
- Big pipes in panels, cone tops cut on a slant, branch holes cut in a length of main.
- `estimate` adds a job up for a quote.
- `check` warns of bends past the brake's rating, says how many pieces a big part
  needs, and catches parts asked for in both hands that are their own mirror.
- Job files saved on Windows read the same, and mistakes give their line.

## 0.1.0

- Lengths and angles as drawings write them, millimetres or inches.
- Sheet gauges and the shop's materials.
- Bend allowance, setbacks and deduction; brake profiles laid out flat.
- Air bending: die, radius, shortest flange and force.
- Cylinders with square and slant cut ends; right cones and frustums.
- Triangulation: oblique cones, rectangle to round transitions and branches.
- Lobster back elbows with full and half gores.
- Seam and edge allowances on named edges.
- Jobs in TOML; cut lists as text and CSV; drawings as SVG and DXF.
- Nesting by free rectangles on stock sheets.
- `check` for cracking bends, short flanges, coarse elbows, steep transitions and
  heavy seams.
