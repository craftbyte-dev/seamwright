# seamwright

Flat patterns for sheet metal work. Give it the sizes off a drawing and it
works back to the blank to cut: rolled pipe, cones, offset reducers,
rectangle to round transitions, lobster back elbows, branches and their holes,
hoppers, rectangular elbows and press brake profiles, with the seam and edge
allowances added, a cut list, the blanks nested on stock sheets, and drawings
as SVG to print full size or DXF for the cutting table.

## A job

A job is a TOML file naming the sheet and the parts.

```toml
[job]
name = "kitchen extract"
material = "galvanized"
gauge = 24
sheet = "2440 x 1220"

[[part]]
name = "hood"
kind = "transition"
width = 600
length = 400
diameter = 250
height = 300
joint = "lap 10"
edges = { rectangle = "flange 25" }
```

Sizes are taken to the inside of the sheet unless the job says
`faces = "outside"` or `"mean"`, and every part is laid out on the mean line,
the middle of the sheet, which keeps its length when it is rolled or folded.
Lengths can be numbers in the job's `units`, or strings such as `"1-1/2in"`
or `"2' 6\""`.

The kinds of part are `cylinder`, `cone`, `oblique`, `transition`, `elbow`,
`flashing`, `hopper`, `rect-elbow`, `branch` and `profile`. `seamwright format`
prints a job that uses every one of them with every field, and the `examples`
folder has jobs of each sort, one of them in inches and sixteenths.

## Commands

```
seamwright check job.toml            # parts that will crack, will not form or will not fit
seamwright list job.toml             # the cut list, as text or --format csv
seamwright nest job.toml -o out      # blanks on sheets, a drawing of each, the offcuts
seamwright draw job.toml -o out      # one drawing per piece, svg or --format dxf
seamwright draw job.toml -o out --title --dimensions --kerf 1.5
seamwright table job.toml --part hood   # true lengths, stations, folds or brake settings
seamwright estimate job.toml --price 1.8 --speed 2500
seamwright export job.toml -o job.json

seamwright bend --angle 90 --radius 2 --thickness 2
seamwright profile "25 90 50 -90 25" --radius 1 --thickness 1.2
seamwright gauges galvanized --units in --material galvanized
seamwright format > reference.toml
```

`check` exits 0 when the job is clean, 3 when it has only warnings and 1 when
a part cannot be made.

## How the patterns are worked out

* Bends take the neutral axis, placed by a K factor from the material's
  temper and the inside radius, or by the job's own `k`. Springback comes
  from the material's yield and modulus, and the drawings say what to bend to.
* Cylinders and right cones roll out exactly; slant cut ends are waves.
* Oblique cones, transitions, branches and hoppers are triangulated: the
  surface is split into thin triangles whose true lengths are kept as they
  are laid flat one against the next.
* Curves get enough points that no chord strays more than half a millimetre.
* Nesting turns each blank into its smallest rectangle and packs the
  rectangles by free space, a quarter turn where that fits tighter.

## Building

Rust 1.84 or later. `cargo test` runs the tests in `tests/`.
