use seamwright::check::{check, Level};
use seamwright::spec::Job;

fn findings(head: &str, parts: &str) -> Vec<String> {
    let job = Job::parse(&format!(
        "[job]\nname = \"t\"\nmaterial = \"steel\"\n{head}\n{parts}"
    ))
    .unwrap();
    check(&job).iter().map(|f| f.to_string()).collect()
}

#[test]
fn a_clean_job() {
    let f = findings(
        "thickness = 1",
        "[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 200\nheight = 500\n",
    );
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn a_tight_radius_and_short_flanges() {
    let f = findings(
        "thickness = 2",
        "[[part]]\nname = \"angle\"\nkind = \"profile\"\nprofile = \"5 90 40\"\nlength = 500\nradius = 1\n",
    );
    assert_eq!(
        f,
        [
            "warning: angle: an inside radius of 1.00 is under the 2.00 that mild-steel takes without cracking",
            "warning: angle: leg 1 is 5 long, shorter than the 8.5 a 12 mm die holds at 90 degrees",
        ]
    );
}

#[test]
fn inner_legs_are_not_free_flanges() {
    let f = findings(
        "thickness = 1",
        "[[part]]\nname = \"hat\"\nkind = \"profile\"\nprofile = \"20 90 4.1 90 20\"\nlength = 500\n",
    );
    // Leg 2 clears its setbacks but is under the 4.2 a 6 mm die holds; it is
    // not a free flange, so nothing is said.
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn coarse_and_tight_elbows() {
    let f = findings(
        "thickness = 0.6",
        "[[part]]\nname = \"bend\"\nkind = \"elbow\"\ndiameter = 300\nradius = 250\npieces = 3\n",
    );
    assert_eq!(
        f,
        [
            "warning: bend: each joint turns 45.0 degrees; 4 pieces would keep them to 30",
            "warning: bend: a bend radius under the diameter (250 under 300) is a tight elbow that chokes flow",
        ]
    );
}

#[test]
fn a_steep_transition() {
    let f = findings(
        "thickness = 0.8",
        "[[part]]\nname = \"hood\"\nkind = \"transition\"\nwidth = 1000\nlength = 800\ndiameter = 200\nheight = 150\n",
    );
    assert_eq!(f.len(), 1);
    assert!(f[0].starts_with("warning: hood: a side slopes 7"), "{f:?}");
    let gentle = findings(
        "thickness = 0.8",
        "[[part]]\nname = \"hood\"\nkind = \"transition\"\nwidth = 400\nlength = 400\ndiameter = 300\nheight = 400\n",
    );
    assert!(gentle.is_empty(), "{gentle:?}");
}

#[test]
fn seams_too_heavy_for_the_machine() {
    let f = findings(
        "thickness = 1.5",
        "[[part]]\nname = \"duct\"\nkind = \"cylinder\"\ndiameter = 400\nheight = 1000\njoint = \"pittsburgh 8\"\nedges = { top = \"grooved 6\", bottom = \"pittsburgh 8\" }\n",
    );
    assert_eq!(
        f,
        ["warning: duct: a pittsburgh seam in 1.50 mm sheet is past the 1.32 mm such seams close in"]
    );
    let f = findings(
        "thickness = 2",
        "[[part]]\nname = \"duct\"\nkind = \"cylinder\"\ndiameter = 400\nheight = 1000\njoint = \"grooved 6\"\n",
    );
    assert_eq!(f.len(), 1);
    assert!(f[0].contains("grooved seam in 2.00 mm"));
}

#[test]
fn errors_come_first() {
    let f = findings(
        "thickness = 1\nsheet = \"1000 x 500\"",
        concat!(
            "[[part]]\nname = \"bend\"\nkind = \"elbow\"\ndiameter = 100\nradius = 200\npieces = 3\n",
            "[[part]]\nname = \"wrap\"\nkind = \"cylinder\"\ndiameter = 600\nheight = 300\n",
            "[[part]]\nname = \"short\"\nkind = \"profile\"\nprofile = \"1 90 50\"\nlength = 10\n",
        ),
    );
    assert_eq!(f.len(), 4, "{f:?}");
    assert_eq!(
        f[0],
        "error: wrap: wrap is 1888 x 300, bigger than the sheet; pieces = 2 would fit"
    );
    assert_eq!(
        f[1],
        "error: short: profile: leg 1 is 1 long but its bends take 2.000 of it"
    );
    assert!(f[2].starts_with("warning: bend: each joint"));
    assert!(f[3].starts_with("warning: short: leg 1 is 1 long"));
    let job = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n").unwrap();
    assert!(check(&job).is_empty());
    assert!(Level::Error > Level::Warning);
}

#[test]
fn a_part_that_is_its_own_mirror() {
    let f = findings(
        "thickness = 1",
        "[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 200\nheight = 500\nhand = \"both\"\n",
    );
    assert_eq!(
        f,
        ["warning: pipe: the pattern is its own mirror image: both hands would be two of the same"]
    );
    let f = findings(
        "thickness = 1",
        "[[part]]\nname = \"cap\"\nkind = \"cone\"\nbase = 300\nheight = 100\nhand = \"left\"\n",
    );
    assert_eq!(
        f,
        ["warning: cap: the pattern is its own mirror image: the left hand is the same as the right"]
    );
    // A hopper with its outlet off to one side and the y axis differs in its two hands.
    let f = findings(
        "thickness = 1",
        "[[part]]\nname = \"bin\"\nkind = \"hopper\"\nwidth = 600\nlength = 400\noutlet = [200, 200]\nheight = 300\noffset = [100, 50]\nhand = \"both\"\n",
    );
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn big_cones_are_told_how_many_pieces() {
    let f = findings(
        "thickness = 1\nsheet = \"2500 x 1250\"",
        "[[part]]\nname = \"bin\"\nkind = \"cone\"\nbase = 2000\ntop = 800\nheight = 600\n",
    );
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with("error: bin: bin is ") && f[0].ends_with("; pieces = 3 would fit"),
        "{f:?}"
    );
    let f = findings(
        "thickness = 1\nsheet = \"2500 x 1250\"",
        "[[part]]\nname = \"bin\"\nkind = \"cone\"\nbase = 2000\ntop = 800\nheight = 600\npieces = 3\n",
    );
    assert!(f.is_empty(), "{f:?}");
    // A part that cannot be split keeps the plain advice.
    let f = findings(
        "thickness = 1\nsheet = \"600 x 600\"",
        "[[part]]\nname = \"hood\"\nkind = \"transition\"\nwidth = 600\nlength = 600\ndiameter = 400\nheight = 400\n",
    );
    assert!(f.iter().any(|m| m.ends_with("; cut it in pieces")), "{f:?}");
}

#[test]
fn a_bend_too_heavy_for_the_brake() {
    // Six metres of 6 mm steel over a 50 mm die: 1.42 x 400 x 36 / 50 x 6 kN.
    let f = findings(
        "thickness = 6\nbrake = 200",
        "[[part]]\nname = \"angle\"\nkind = \"profile\"\nprofile = \"75 90 75\"\nlength = 6000\nradius = 6\n",
    );
    let tonnes = 1.42 * 400.0 * 36.0 / 50.0 * 6.0 / 9.80665;
    assert_eq!(
        f,
        [format!("error: angle: bending 6000 mm in a 50 mm die takes {tonnes:.0} t, more than the 200 t brake")]
    );
    let f = findings(
        "thickness = 6\nbrake = 300",
        "[[part]]\nname = \"angle\"\nkind = \"profile\"\nprofile = \"75 90 75\"\nlength = 6000\nradius = 6\n",
    );
    assert!(f.is_empty(), "{f:?}");
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\nbrake = 0\n")
        .unwrap_err();
    assert_eq!(e.to_string(), "job: brake must be above zero");
}
