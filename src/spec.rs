//! A job written in TOML: the sheet, and the parts to lay out of it.
//!
//! ```toml
//! [job]
//! name = "kitchen extract"
//! units = "mm"
//! material = "galvanized"
//! gauge = 22
//!
//! [[part]]
//! name = "hood"
//! kind = "transition"
//! width = 600
//! length = 400
//! diameter = 250
//! height = 300
//! ```
//!
//! A part may close with a `joint = "grooved 6"` on its seam edges, and take
//! finishes on its other edges with `edges = { top = "wired 3", base = "flange 12" }`.
//!
//! A length may be a number, in the job's units, or a string such as
//! `"1-1/2in"`. Sizes are taken to the inside of the sheet unless the job says
//! `faces = "outside"` or `"mean"`.

use crate::error::{Error, PartContext, Result};
use crate::geom::{p2, P2};
use crate::material::Material;
use crate::nest::Stock;
use crate::seam::Seam;
use crate::units::{check_denominator, parse_angle, parse_length, Unit};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum Value {
    Number(f64),
    Text(String),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSpec {
    job: RawJob,
    #[serde(default)]
    part: Vec<RawPart>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawJob {
    name: String,
    #[serde(default)]
    units: Option<String>,
    material: String,
    #[serde(default)]
    gauge: Option<u32>,
    #[serde(default)]
    thickness: Option<Value>,
    #[serde(default)]
    k: Option<f64>,
    #[serde(default)]
    faces: Option<String>,
    #[serde(default)]
    sheet: Option<String>,
    #[serde(default)]
    gap: Option<Value>,
    #[serde(default)]
    margin: Option<Value>,
    #[serde(default)]
    fractions: Option<u32>,
    #[serde(default)]
    brake: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPart {
    name: Option<String>,
    kind: String,
    quantity: Option<u32>,
    diameter: Option<Value>,
    base: Option<Value>,
    top: Option<Value>,
    height: Option<Value>,
    width: Option<Value>,
    length: Option<Value>,
    radius: Option<Value>,
    angle: Option<Value>,
    tilt: Option<Value>,
    tangent: Option<Value>,
    offset: Option<[Value; 2]>,
    pieces: Option<u32>,
    seam: Option<String>,
    halves: Option<bool>,
    profile: Option<String>,
    dimensions: Option<String>,
    joint: Option<String>,
    edges: Option<std::collections::BTreeMap<String, String>>,
    main: Option<Value>,
    eccentric: Option<Value>,
    depth: Option<Value>,
    outlet: Option<[Value; 2]>,
    separate: Option<bool>,
    strip: Option<bool>,
    run: Option<Value>,
    hand: Option<String>,
}

/// Which face of the sheet the sizes of a job are measured to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Faces {
    Inside,
    Outside,
    Mean,
}

impl Faces {
    /// Bring a diameter or a width to the mean line of the sheet.
    pub fn to_mean(self, size: f64, thickness: f64) -> f64 {
        match self {
            Faces::Inside => size + thickness,
            Faces::Outside => size - thickness,
            Faces::Mean => size,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Cylinder {
        diameter: f64,
        height: f64,
        tilt: f64,
        pieces: usize,
    },
    Cone {
        base: f64,
        top: f64,
        height: f64,
        pieces: usize,
        tilt: f64,
    },
    Oblique {
        base: f64,
        top: f64,
        height: f64,
        offset: P2,
    },
    Transition {
        width: f64,
        length: f64,
        diameter: f64,
        height: f64,
        offset: P2,
        corner_seam: bool,
        halves: bool,
    },
    Elbow {
        diameter: f64,
        radius: f64,
        angle: f64,
        pieces: usize,
        tangent: f64,
        /// Cut every gore from one strip rather than one by one.
        strip: bool,
    },
    Flashing {
        diameter: f64,
        pitch: f64,
        collar: f64,
        plate: (f64, f64),
    },
    Hopper {
        width: f64,
        length: f64,
        outlet: (f64, f64),
        height: f64,
        offset: P2,
        separate: bool,
    },
    RectElbow {
        width: f64,
        depth: f64,
        radius: f64,
        angle: f64,
        tangent: f64,
    },
    Branch {
        main: f64,
        diameter: f64,
        angle: f64,
        eccentric: f64,
        length: f64,
        /// A length of main to cut the hole in; the hole is a template without it.
        run: Option<f64>,
    },
    Profile {
        profile: String,
        length: f64,
        radius: Option<f64>,
        inside: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: String,
    pub quantity: usize,
    pub kind: Kind,
    /// The seam that closes the part, on its two seam edges.
    pub joint: Option<Seam>,
    /// Finishes and joints on other edges, by edge name, in name order.
    pub edges: Vec<(String, Seam)>,
    pub hand: Hand,
}

/// Which hand of a part to make: as drawn, its mirror image, or one of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    Right,
    Left,
    Both,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub name: String,
    pub unit: Unit,
    pub material: &'static Material,
    pub thickness: f64,
    pub gauge: Option<u32>,
    /// A K factor given by the job, in place of the material's rule of thumb.
    pub k: Option<f64>,
    pub faces: Faces,
    /// The stock sheet to nest on, when the job names one.
    pub sheet: Option<Stock>,
    /// For a job in inches, print sizes to this fraction of an inch.
    pub fractions: Option<u32>,
    /// The rating of the shop's press brake, in metric tonnes.
    pub brake: Option<f64>,
    pub parts: Vec<Part>,
}

const BYTE_ORDER_MARK: char = '\u{feff}';

/// The line and column, counted from one, of a byte offset into `text`.
pub fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    (line, before[start..].chars().count() + 1)
}

/// Read a sheet size such as `2440 x 1220` or `96x48in`. A unit written
/// after the second size holds for both.
pub fn parse_sheet(text: &str, unit: Unit) -> Result<(f64, f64)> {
    let lower = text.trim().to_ascii_lowercase();
    let (a, b) = lower
        .split_once('x')
        .ok_or_else(|| Error::parse("sheet size", text))?;
    let b = b.trim();
    let unit = if b.ends_with("in") || b.ends_with('"') {
        Unit::Inch
    } else if b.ends_with("mm") {
        Unit::Mm
    } else {
        unit
    };
    let a = parse_length(a, unit).map_err(|_| Error::parse("sheet size", text))?;
    let b = parse_length(b, unit).map_err(|_| Error::parse("sheet size", text))?;
    Ok((a, b))
}

/// The fields each kind of part takes beyond the name, kind, quantity and
/// hand that every part may have.
const FIELDS: [(&str, &[&str]); 10] = [
    (
        "cylinder",
        &["diameter", "height", "tilt", "pieces", "joint", "edges"],
    ),
    (
        "cone",
        &["base", "top", "height", "pieces", "tilt", "joint", "edges"],
    ),
    (
        "oblique",
        &["base", "top", "height", "offset", "joint", "edges"],
    ),
    (
        "transition",
        &[
            "width", "length", "diameter", "height", "offset", "seam", "halves", "joint", "edges",
        ],
    ),
    (
        "elbow",
        &[
            "diameter", "radius", "angle", "pieces", "tangent", "strip", "joint", "edges",
        ],
    ),
    (
        "flashing",
        &[
            "diameter", "angle", "height", "width", "length", "joint", "edges",
        ],
    ),
    (
        "hopper",
        &[
            "width", "length", "outlet", "height", "offset", "separate", "joint", "edges",
        ],
    ),
    (
        "rect-elbow",
        &[
            "width", "depth", "radius", "angle", "tangent", "joint", "edges",
        ],
    ),
    (
        "branch",
        &[
            "main",
            "diameter",
            "angle",
            "eccentric",
            "length",
            "run",
            "joint",
            "edges",
        ],
    ),
    ("profile", &["profile", "length", "radius", "dimensions"]),
];

/// Every kind of part, and the fields each takes beyond name, kind and quantity.
pub fn kinds() -> &'static [(&'static str, &'static [&'static str])] {
    &FIELDS
}

impl RawPart {
    fn given(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        let mut note = |name: &'static str, present: bool| {
            if present {
                out.push(name);
            }
        };
        note("diameter", self.diameter.is_some());
        note("base", self.base.is_some());
        note("top", self.top.is_some());
        note("height", self.height.is_some());
        note("width", self.width.is_some());
        note("length", self.length.is_some());
        note("radius", self.radius.is_some());
        note("angle", self.angle.is_some());
        note("tilt", self.tilt.is_some());
        note("tangent", self.tangent.is_some());
        note("offset", self.offset.is_some());
        note("pieces", self.pieces.is_some());
        note("seam", self.seam.is_some());
        note("halves", self.halves.is_some());
        note("profile", self.profile.is_some());
        note("dimensions", self.dimensions.is_some());
        note("joint", self.joint.is_some());
        note("edges", self.edges.is_some());
        note("main", self.main.is_some());
        note("eccentric", self.eccentric.is_some());
        note("depth", self.depth.is_some());
        note("outlet", self.outlet.is_some());
        note("separate", self.separate.is_some());
        note("strip", self.strip.is_some());
        note("run", self.run.is_some());
        out
    }
}

struct Reader {
    unit: Unit,
}

impl Reader {
    fn length(&self, v: &Value) -> Result<f64> {
        match v {
            Value::Number(n) => Ok(n * self.unit.scale()),
            Value::Text(t) => parse_length(t, self.unit),
        }
    }

    fn need(&self, what: &'static str, v: &Option<Value>) -> Result<f64> {
        match v {
            Some(v) => self.length(v),
            None => Err(Error::invalid("part", format!("needs a {what}"))),
        }
    }

    fn or(&self, v: &Option<Value>, default: f64) -> Result<f64> {
        v.as_ref().map_or(Ok(default), |v| self.length(v))
    }

    fn angle(&self, v: &Option<Value>, default: Option<f64>) -> Result<f64> {
        match (v, default) {
            (Some(Value::Number(n)), _) => Ok(*n),
            (Some(Value::Text(t)), _) => parse_angle(t),
            (None, Some(d)) => Ok(d),
            (None, None) => Err(Error::invalid("part", "needs an angle")),
        }
    }

    fn offset(&self, v: &Option<[Value; 2]>) -> Result<P2> {
        match v {
            Some([x, y]) => Ok(p2(self.length(x)?, self.length(y)?)),
            None => Ok(P2::default()),
        }
    }
}

fn read_part(raw: &RawPart, index: usize, r: &Reader) -> Result<Part> {
    let allowed = FIELDS
        .iter()
        .find(|(k, _)| *k == raw.kind)
        .map(|(_, f)| *f)
        .ok_or_else(|| {
            let kinds: Vec<_> = FIELDS.iter().map(|(k, _)| *k).collect();
            Error::invalid(
                "part",
                format!("kind {:?} is not one of {}", raw.kind, kinds.join(", ")),
            )
        })?;
    if let Some(f) = raw.given().into_iter().find(|f| !allowed.contains(f)) {
        let article = if raw.kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        return Err(Error::invalid(
            "part",
            format!("{article} {} has no {f}", raw.kind),
        ));
    }
    let count = |v: Option<u32>, default: u32| v.unwrap_or(default) as usize;
    let kind = match raw.kind.as_str() {
        "cylinder" => Kind::Cylinder {
            diameter: r.need("diameter", &raw.diameter)?,
            height: r.need("height", &raw.height)?,
            tilt: r.angle(&raw.tilt, Some(0.0))?,
            pieces: count(raw.pieces, 1),
        },
        "cone" => Kind::Cone {
            base: r.need("base", &raw.base)?,
            top: r.or(&raw.top, 0.0)?,
            height: r.need("height", &raw.height)?,
            pieces: count(raw.pieces, 1),
            tilt: r.angle(&raw.tilt, Some(0.0))?,
        },
        "oblique" => Kind::Oblique {
            base: r.need("base", &raw.base)?,
            top: r.or(&raw.top, 0.0)?,
            height: r.need("height", &raw.height)?,
            offset: r.offset(&raw.offset)?,
        },
        "transition" => Kind::Transition {
            width: r.need("width", &raw.width)?,
            length: r.need("length", &raw.length)?,
            diameter: r.need("diameter", &raw.diameter)?,
            height: r.need("height", &raw.height)?,
            offset: r.offset(&raw.offset)?,
            corner_seam: match raw.seam.as_deref() {
                None | Some("side") => false,
                Some("corner") => true,
                Some(other) => return Err(Error::parse("seam", other)),
            },
            halves: raw.halves.unwrap_or(false),
        },
        "elbow" => Kind::Elbow {
            diameter: r.need("diameter", &raw.diameter)?,
            radius: r.need("radius", &raw.radius)?,
            angle: r.angle(&raw.angle, Some(90.0))?,
            pieces: count(raw.pieces, 5),
            tangent: r.or(&raw.tangent, 0.0)?,
            strip: raw.strip.unwrap_or(false),
        },
        "flashing" => Kind::Flashing {
            diameter: r.need("diameter", &raw.diameter)?,
            pitch: r.angle(&raw.angle, None)?,
            collar: r.need("height", &raw.height)?,
            plate: (r.need("width", &raw.width)?, r.need("length", &raw.length)?),
        },
        "hopper" => Kind::Hopper {
            width: r.need("width", &raw.width)?,
            length: r.need("length", &raw.length)?,
            outlet: match &raw.outlet {
                Some([w, l]) => (r.length(w)?, r.length(l)?),
                None => return Err(Error::invalid("part", "needs an outlet")),
            },
            height: r.need("height", &raw.height)?,
            offset: r.offset(&raw.offset)?,
            separate: raw.separate.unwrap_or(false),
        },
        "rect-elbow" => Kind::RectElbow {
            width: r.need("width", &raw.width)?,
            depth: r.need("depth", &raw.depth)?,
            radius: r.need("radius", &raw.radius)?,
            angle: r.angle(&raw.angle, Some(90.0))?,
            tangent: r.or(&raw.tangent, 0.0)?,
        },
        "branch" => Kind::Branch {
            main: r.need("main", &raw.main)?,
            diameter: r.need("diameter", &raw.diameter)?,
            angle: r.angle(&raw.angle, Some(90.0))?,
            eccentric: r.or(&raw.eccentric, 0.0)?,
            length: r.need("length", &raw.length)?,
            run: raw.run.as_ref().map(|v| r.length(v)).transpose()?,
        },
        _ => Kind::Profile {
            profile: raw
                .profile
                .clone()
                .ok_or_else(|| Error::invalid("part", "needs a profile"))?,
            length: r.need("length", &raw.length)?,
            radius: raw.radius.as_ref().map(|v| r.length(v)).transpose()?,
            inside: match raw.dimensions.as_deref() {
                None | Some("outside") => false,
                Some("inside") => true,
                Some(other) => return Err(Error::parse("dimensions", other)),
            },
        },
    };
    let quantity = count(raw.quantity, 1);
    if quantity == 0 {
        return Err(Error::invalid("part", "quantity must be at least one"));
    }
    let joint = raw
        .joint
        .as_deref()
        .map(|j| Seam::parse(j, r.unit))
        .transpose()?;
    let mut edges = Vec::new();
    for (edge, text) in raw.edges.iter().flatten() {
        if edge.starts_with("seam ") && joint.is_some() {
            return Err(Error::invalid(
                "part",
                format!("the {edge} edge already takes the joint"),
            ));
        }
        edges.push((edge.clone(), Seam::parse(text, r.unit)?));
    }
    Ok(Part {
        name: raw
            .name
            .clone()
            .unwrap_or_else(|| format!("{} {}", raw.kind, index + 1)),
        quantity,
        kind,
        joint,
        edges,
        hand: match raw.hand.as_deref() {
            None | Some("right") => Hand::Right,
            Some("left") => Hand::Left,
            Some("both") => Hand::Both,
            Some(other) => return Err(Error::parse("hand", other)),
        },
    })
}

impl Job {
    pub fn parse(text: &str) -> Result<Job> {
        // A file saved by a Windows editor may start with a byte order mark.
        let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
        let raw: RawSpec = toml::from_str(text).map_err(|e| {
            let at = e
                .span()
                .map(|span| {
                    let (line, column) = line_and_column(text, span.start);
                    format!("line {line}, column {column}: ")
                })
                .unwrap_or_default();
            Error::invalid("spec", format!("{at}{}", e.message()))
        })?;
        let unit = match &raw.job.units {
            Some(u) => Unit::from_name(u)?,
            None => Unit::Mm,
        };
        let r = Reader { unit };
        let material = Material::by_name(&raw.job.material)?;
        let thickness = match (&raw.job.thickness, raw.job.gauge) {
            (Some(_), Some(_)) => {
                return Err(Error::invalid(
                    "job",
                    "give a thickness or a gauge, not both",
                ))
            }
            (Some(t), None) => r.length(t)?,
            (None, Some(g)) => match material.gauge {
                Some(sys) => sys.thickness(g)?,
                None => {
                    return Err(Error::invalid(
                        "job",
                        format!("{} is not sold by gauge: give a thickness", material.name),
                    ))
                }
            },
            (None, None) => return Err(Error::invalid("job", "needs a thickness or a gauge")),
        };
        if thickness.is_nan() || thickness <= 0.0 || thickness.is_infinite() {
            return Err(Error::invalid("job", "thickness must be above zero"));
        }
        let faces = match raw.job.faces.as_deref() {
            None | Some("inside") => Faces::Inside,
            Some("outside") => Faces::Outside,
            Some("mean") => Faces::Mean,
            Some(other) => return Err(Error::parse("faces", other)),
        };
        let mut parts = Vec::new();
        for (i, p) in raw.part.iter().enumerate() {
            let label = p
                .name
                .clone()
                .unwrap_or_else(|| format!("{} {}", p.kind, i + 1));
            parts.push(read_part(p, i, &r).part(&label)?);
        }
        let mut seen = std::collections::HashSet::new();
        if let Some(dup) = parts.iter().find(|p| !seen.insert(p.name.clone())) {
            return Err(Error::invalid(
                "job",
                format!("two parts are named {:?}", dup.name),
            ));
        }
        let sheet = match &raw.job.sheet {
            Some(text) => {
                let (w, h) = parse_sheet(text, unit)?;
                let mut stock = Stock::new(w, h)?;
                if let Some(g) = &raw.job.gap {
                    stock.gap = r.length(g)?;
                }
                if let Some(m) = &raw.job.margin {
                    stock.margin = r.length(m)?;
                }
                Some(stock)
            }
            None if raw.job.gap.is_some() || raw.job.margin.is_some() => {
                return Err(Error::invalid("job", "a gap or margin needs a sheet"))
            }
            None => None,
        };
        let fractions = raw.job.fractions.map(check_denominator).transpose()?;
        if fractions.is_some() && unit != Unit::Inch {
            return Err(Error::invalid("job", "fractions are for jobs in inches"));
        }
        if let Some(t) = raw.job.brake {
            crate::error::positive("job", "brake", t)?;
        }
        Ok(Job {
            fractions,
            brake: raw.job.brake,
            name: raw.job.name,
            unit,
            material,
            thickness,
            gauge: raw.job.gauge,
            k: raw.job.k,
            faces,
            sheet,
            parts,
        })
    }
}
