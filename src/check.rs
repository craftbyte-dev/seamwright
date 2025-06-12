//! Checks a job before metal is cut: things that will crack, will not form on
//! the machines the shop has, or will not fit the sheet.

use crate::brake;
use crate::elbow::Elbow;
use crate::job::Piece;
use crate::nest::Stock;
use crate::pattern::Pattern;
use crate::profile::Profile;
use crate::seam::Seam;
use crate::spec::{Hand, Job, Kind, Part};
use crate::transition::RectToRound;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Worth a second look; the part can still be made.
    Warning,
    /// The part cannot be made as drawn.
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub level: Level,
    pub part: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.level {
            Level::Warning => "warning",
            Level::Error => "error",
        };
        write!(f, "{level}: {}: {}", self.part, self.message)
    }
}

/// The thickest sheet a roll forming machine closes a Pittsburgh lock in:
/// 18 gauge galvanised, about 1.3 mm.
pub const PITTSBURGH_MAX: f64 = 1.32;
/// The thickest sheet a grooved seam is closed in by hand.
pub const GROOVED_MAX: f64 = 1.6;
/// Joints in a round elbow turning more than this look and flow badly.
pub const ELBOW_JOINT_MAX: f64 = 30.0;
/// Sides of a transition sloping more than this from its axis.
pub const TRANSITION_SLOPE_MAX: f64 = 45.0;

struct Checker<'a> {
    job: &'a Job,
    out: Vec<Finding>,
}

impl Checker<'_> {
    fn note(&mut self, level: Level, part: &str, message: String) {
        self.out.push(Finding {
            level,
            part: part.to_string(),
            message,
        });
    }

    fn seams(&mut self, part: &Part) {
        let t = self.job.thickness;
        let seams = part.joint.iter().chain(part.edges.iter().map(|(_, s)| s));
        let mut said = Vec::new();
        for s in seams {
            let limit = match s {
                Seam::Pittsburgh { .. } => Some(PITTSBURGH_MAX),
                Seam::Grooved { .. } => Some(GROOVED_MAX),
                _ => None,
            };
            if let Some(max) = limit {
                if t > max && !said.contains(&s.name()) {
                    said.push(s.name());
                    self.note(
                        Level::Warning,
                        &part.name,
                        format!(
                            "a {} seam in {t:.2} mm sheet is past the {max} mm such seams close in",
                            s.name()
                        ),
                    );
                }
            }
        }
    }

    fn profile(&mut self, part: &Part, text: &str, radius: Option<f64>) {
        let Ok(p) = Profile::parse(text) else { return };
        let t = self.job.thickness;
        let m = self.job.material;
        let r = radius.unwrap_or_else(|| self.job.default_radius());
        if r < m.min_radius * t - 1e-9 {
            self.note(
                Level::Warning,
                &part.name,
                format!(
                    "an inside radius of {r:.2} is under the {:.2} that {} takes without cracking",
                    m.min_radius * t,
                    m.name
                ),
            );
        }
        let die = brake::choose_die(t);
        if let (Some(rating), Some(length)) = (self.job.brake, part_length(part)) {
            let worst = p.angles.iter().map(|a| a.abs()).fold(1.0, f64::max);
            if let Ok(s) = brake::Setup::plan(m, t, worst, length, Some(die)) {
                if s.force.tonnes() > rating {
                    self.note(
                        Level::Error,
                        &part.name,
                        format!(
                            "bending {} mm in a {die} mm die takes {:.0} t, more than the {rating} t brake",
                            crate::svg::num(length),
                            s.force.tonnes()
                        ),
                    );
                }
            }
        }
        for (i, a) in p.angles.iter().enumerate() {
            let need = brake::min_flange(die, a.abs());
            for leg in [i, i + 1] {
                // Only the legs at the ends are free flanges; inner legs rest on
                // the die from either side.
                if (leg == 0 || leg == p.legs.len() - 1) && p.legs[leg] < need {
                    self.note(
                        Level::Warning,
                        &part.name,
                        format!(
                            "leg {} is {} long, shorter than the {need:.1} a {die} mm die holds at {} degrees",
                            leg + 1,
                            crate::svg::num(p.legs[leg]),
                            crate::svg::num(a.abs())
                        ),
                    );
                }
            }
        }
    }

    fn elbow(&mut self, part: &Part, diameter: f64, radius: f64, angle: f64, pieces: usize) {
        let Ok(e) = Elbow::new(diameter, radius, angle, pieces) else {
            return;
        };
        if e.joint_angle() > ELBOW_JOINT_MAX + 1e-9 {
            let want = (angle / ELBOW_JOINT_MAX).ceil() as usize + 1;
            self.note(
                Level::Warning,
                &part.name,
                format!(
                    "each joint turns {:.1} degrees; {want} pieces would keep them to {ELBOW_JOINT_MAX}",
                    e.joint_angle()
                ),
            );
        }
        if radius < diameter {
            self.note(
                Level::Warning,
                &part.name,
                format!(
                    "a bend radius under the diameter ({} under {}) is a tight elbow that chokes flow",
                    crate::svg::num(radius),
                    crate::svg::num(diameter)
                ),
            );
        }
    }

    fn transition(&mut self, part: &Part, t: &RectToRound) {
        let worst = t
            .side_slopes()
            .into_iter()
            .chain(t.corner_slopes())
            .fold(0.0, f64::max);
        if worst > TRANSITION_SLOPE_MAX {
            self.note(
                Level::Warning,
                &part.name,
                format!(
                    "a side slopes {worst:.0} degrees from the axis; over {TRANSITION_SLOPE_MAX} it is hard to form and to seal"
                ),
            );
        }
    }

    /// A part asked for in both hands, or left handed, when its pattern is
    /// its own mirror image: two of the same, or the same, would be cut.
    fn hand(&mut self, part: &Part) {
        if part.hand == Hand::Right {
            return;
        }
        let plain = Part {
            hand: Hand::Right,
            ..part.clone()
        };
        let Ok(pieces) = self.job.part_pieces(&plain) else {
            return;
        };
        let same = pieces.iter().all(|p| {
            let mut m = p.pattern.clone();
            m.mirror();
            same_outline(&p.pattern, &m)
        });
        if same {
            let what = match part.hand {
                Hand::Both => "both hands would be two of the same",
                _ => "the left hand is the same as the right",
            };
            self.note(
                Level::Warning,
                &part.name,
                format!("the pattern is its own mirror image: {what}"),
            );
        }
    }

    /// For a cone or cylinder, the fewest pieces whose every pattern fits the
    /// sheet, up to twelve.
    fn pieces_to_fit(&self, name: &str, stock: Stock) -> Option<usize> {
        let part = self.job.parts.iter().find(|p| p.name == name)?;
        let (uw, uh) = (
            stock.width - 2.0 * stock.margin,
            stock.height - 2.0 * stock.margin,
        );
        (2..=12).find(|&n| {
            let mut trial = part.clone();
            match &mut trial.kind {
                Kind::Cone { pieces, .. } | Kind::Cylinder { pieces, .. } => *pieces = n,
                _ => return false,
            }
            self.job.part_pieces(&trial).is_ok_and(|ps| {
                ps.iter().all(|p| {
                    let mut pat = p.pattern.clone();
                    pat.turn_to_fit();
                    let b = pat.bounds();
                    let (w, h) = (b.width(), b.height());
                    (w <= uw && h <= uh) || (h <= uw && w <= uh)
                })
            })
        })
    }

    fn sheet(&mut self, pieces: &[Piece], stock: Stock) {
        let (uw, uh) = (
            stock.width - 2.0 * stock.margin,
            stock.height - 2.0 * stock.margin,
        );
        for p in pieces.iter().filter(|p| !p.template) {
            let mut pattern = p.pattern.clone();
            pattern.turn_to_fit();
            let b = pattern.bounds();
            let (w, h) = (b.width(), b.height());
            if !((w <= uw && h <= uh) || (h <= uw && w <= uh)) {
                let advice = match self.pieces_to_fit(&p.part, stock) {
                    Some(n) => format!("pieces = {n} would fit"),
                    None => "cut it in pieces".to_string(),
                };
                self.note(
                    Level::Error,
                    &p.part,
                    format!(
                        "{} is {:.0} x {:.0}, bigger than the sheet; {advice}",
                        pattern.name, w, h
                    ),
                );
            }
        }
    }
}

/// The length along the bends of a profile part.
fn part_length(part: &Part) -> Option<f64> {
    match part.kind {
        Kind::Profile { length, .. } => Some(length),
        _ => None,
    }
}

/// Whether two patterns have the same outline, point for point in any order.
fn same_outline(a: &Pattern, b: &Pattern) -> bool {
    if a.outline.len() != b.outline.len() {
        return false;
    }
    let key = |p: &Pattern| {
        let mut v: Vec<(i64, i64)> = p
            .outline
            .iter()
            .map(|q| ((q.x * 1000.0).round() as i64, (q.y * 1000.0).round() as i64))
            .collect();
        v.sort_unstable();
        v
    };
    key(a) == key(b)
}

/// Every finding for the job, errors first, then in the order of the parts.
pub fn check(job: &Job) -> Vec<Finding> {
    let mut c = Checker {
        job,
        out: Vec::new(),
    };
    for part in &job.parts {
        c.seams(part);
        c.hand(part);
        match &part.kind {
            Kind::Profile {
                profile, radius, ..
            } => c.profile(part, profile, *radius),
            Kind::Elbow {
                diameter,
                radius,
                angle,
                pieces,
                ..
            } => c.elbow(part, *diameter, *radius, *angle, *pieces),
            Kind::Transition {
                width,
                length,
                diameter,
                height,
                offset,
                ..
            } => {
                if let Ok(mut t) = RectToRound::new(*width, *length, *diameter, *height) {
                    t.offset = *offset;
                    c.transition(part, &t);
                }
            }
            _ => {}
        }
        match job.part_pieces(part) {
            Ok(pieces) => {
                if let Some(stock) = job.sheet {
                    c.sheet(&pieces, stock);
                }
            }
            Err(e) => c.note(Level::Error, &part.name, e.to_string()),
        }
    }
    let mut out = c.out;
    out.sort_by(|a, b| b.level.cmp(&a.level));
    out
}
