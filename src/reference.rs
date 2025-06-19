//! The reference job printed by `seamwright format`: every kind of part, with
//! every field it takes. It is itself a job that reads and checks clean, so it
//! can be copied and cut down.

pub const REFERENCE: &str = r#"# seamwright job reference. Every field is shown; most have defaults.

[job]
name = "reference"
units = "mm"                 # mm or in; bare numbers are taken in these
material = "galvanized"      # mild-steel, galvanized, stainless-304, stainless-316,
                             # aluminium-3003, aluminium-5052, aluminium-6061, copper, brass
gauge = 24                   # or thickness = 0.7, not both
# k = 0.44                   # a K factor for every bend, in place of the material's
faces = "inside"             # sizes are to the inside, outside or mean line of the sheet
sheet = "2440 x 1220"        # stock sheet for nesting
gap = 5                      # between blanks on the sheet
margin = 10                  # clear round the sheet edge
# fractions = 16             # jobs in inches: print sizes to sixteenths
# brake = 100                # the press brake's rating in tonnes, for check

# A joint closes a part on its two seam edges; edges takes finishes and
# joints on the others. Seams: lap, grooved, pittsburgh, standing, hem,
# double-hem, wired and flange, each with a size.

[[part]]
name = "pipe"
kind = "cylinder"
diameter = 200
height = 600
tilt = 0                     # slant of the top cut, degrees
pieces = 1                   # panels round a pipe too big for one sheet
quantity = 2
joint = "grooved 6"
edges = { top = "flange 10" }   # cylinder edges: top, bottom

[[part]]
name = "reducer"
kind = "cone"
base = 300
top = 200                    # 0 or left out for a cone to a point
height = 150
pieces = 1                   # split a big cone into equal pieces
tilt = 0                     # tilt of the top cut; top is then its diameter on the axis
joint = "lap 10"
edges = { base = "flange 10" }   # cone edges: base, top

[[part]]
name = "offset"
kind = "oblique"
base = 300
top = 200
height = 250
offset = [60, 0]             # centre of the top off the centre of the base
hand = "right"               # right as drawn, left for its mirror, or both; any part takes it
joint = "lap 10"
edges = { top = "lap 20" }   # oblique edges: base, top

[[part]]
name = "hood"
kind = "transition"
width = 500
length = 400
diameter = 250
height = 300
offset = [0, 0]
seam = "side"                # side or corner
halves = false
joint = "lap 10"
edges = { rectangle = "flange 20" }   # transition edges: rectangle, round

[[part]]
name = "bend"
kind = "elbow"
diameter = 200
radius = 300                 # centreline radius
angle = 90
pieces = 5
tangent = 0
strip = false                # cut every gore from one strip
joint = "grooved 6"
edges = { top = "lap 10" }   # gore edges: top, bottom

[[part]]
name = "vent"
kind = "flashing"
diameter = 100
angle = 30                   # roof pitch
height = 150                 # collar above the roof, uphill side
width = 300
length = 350
joint = "lap 10"
edges = { top = "hem 6" }    # collar edges: top, bottom

[[part]]
name = "bin"
kind = "hopper"
width = 600
length = 600
outlet = [200, 200]
height = 400
offset = [0, 0]
separate = false             # cut the four sides apart
joint = "lap 15"
edges = { top = "flange 20" }   # hopper edges: top, bottom

[[part]]
name = "duct bend"
kind = "rect-elbow"
width = 400                  # in the plane of the bend
depth = 250
radius = 200                 # throat radius
angle = 90
tangent = 50
joint = "pittsburgh 8"       # pockets on the cheeks, flanges on the wrappers
edges = { start = "flange 20" }   # every piece has a start and an end

[[part]]
name = "take off"
kind = "branch"
main = 400
diameter = 150
angle = 90
eccentric = 0                # branch axis off the main axis
length = 400                 # main axis to the end of the branch
run = 600                    # a length of main to cut the hole in; a template if left out
joint = "grooved 6"
edges = { foot = "flange 10" }   # branch edges: foot, end

[[part]]
name = "angle"
kind = "profile"
profile = "40 90 40"         # legs and signed bend angles in turn
length = 1000
radius = 1                   # inside radius; the material's least if left out
dimensions = "outside"       # legs to the outside or the inside faces
"#;
