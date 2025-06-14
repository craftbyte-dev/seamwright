//! Nesting blanks on stock sheets.
//!
//! Each blank is first turned into its smallest rectangle, then the
//! rectangles are packed onto sheets, largest first. Each sheet keeps its free
//! space as the largest rectangles that fit in it, overlapping where they
//! must, and a blank goes where it leaves the least over on its shorter side,
//! a quarter turn if that fits tighter. Rectangles waste the corners round
//! curved blanks, but they cut on any table and leave straight offcuts.

use crate::error::{positive, Error, Result};
use crate::geom::{p2, Bounds, P2};
use crate::job::Piece;
use crate::pattern::Pattern;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stock {
    pub width: f64,
    pub height: f64,
    /// Space left between blanks for the cut.
    pub gap: f64,
    /// Space left clear round the edge of the sheet.
    pub margin: f64,
}

impl Stock {
    pub fn new(width: f64, height: f64) -> Result<Stock> {
        positive("sheet", "width", width)?;
        positive("sheet", "height", height)?;
        Ok(Stock {
            width,
            height,
            gap: 5.0,
            margin: 10.0,
        })
    }

    fn usable(&self) -> (f64, f64) {
        (
            self.width - 2.0 * self.margin,
            self.height - 2.0 * self.margin,
        )
    }
}

/// One blank placed on a sheet.
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    /// Which piece of the job, and which copy of it.
    pub piece: usize,
    pub copy: usize,
    /// The blank as it lies on the sheet, in sheet coordinates.
    pub pattern: Pattern,
    pub turned: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sheet {
    pub placements: Vec<Placement>,
    /// The largest clear rectangle left on the sheet, width by height: an
    /// offcut worth keeping, or none if the sheet is full.
    pub offcut: Option<(f64, f64)>,
}

impl Sheet {
    /// The area of the blanks on this sheet.
    pub fn used(&self) -> f64 {
        self.placements.iter().map(|p| p.pattern.area()).sum()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Nest {
    pub stock: Stock,
    pub sheets: Vec<Sheet>,
}

impl Nest {
    /// How much of the sheets bought ends up in blanks, from 0 to 1.
    pub fn utilisation(&self) -> f64 {
        let bought = self.sheets.len() as f64 * self.stock.width * self.stock.height;
        if bought == 0.0 {
            return 0.0;
        }
        self.sheets.iter().map(Sheet::used).sum::<f64>() / bought
    }

    pub fn placed(&self) -> usize {
        self.sheets.iter().map(|s| s.placements.len()).sum()
    }
}

struct Item {
    piece: usize,
    copy: usize,
    pattern: Pattern,
    w: f64,
    h: f64,
}

/// A free rectangle on a sheet, measured from the corner of its usable area.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Free {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Free {
    fn contains(&self, o: &Free) -> bool {
        o.x >= self.x - 1e-9
            && o.y >= self.y - 1e-9
            && o.x + o.w <= self.x + self.w + 1e-9
            && o.y + o.h <= self.y + self.h + 1e-9
    }

    fn overlaps(&self, o: &Free) -> bool {
        o.x < self.x + self.w - 1e-9
            && self.x < o.x + o.w - 1e-9
            && o.y < self.y + self.h - 1e-9
            && self.y < o.y + o.h - 1e-9
    }

    /// What is left of this rectangle round `used`, as up to four maximal
    /// rectangles that may overlap one another.
    fn split(&self, used: &Free) -> Vec<Free> {
        let mut out = Vec::new();
        if used.x > self.x {
            out.push(Free {
                w: used.x - self.x,
                ..*self
            });
        }
        if used.x + used.w < self.x + self.w {
            let x = used.x + used.w;
            out.push(Free {
                x,
                w: self.x + self.w - x,
                ..*self
            });
        }
        if used.y > self.y {
            out.push(Free {
                h: used.y - self.y,
                ..*self
            });
        }
        if used.y + used.h < self.y + self.h {
            let y = used.y + used.h;
            out.push(Free {
                y,
                h: self.y + self.h - y,
                ..*self
            });
        }
        out
    }
}

/// The free space of one sheet, kept as maximal rectangles.
struct Space {
    free: Vec<Free>,
}

impl Space {
    fn new(w: f64, h: f64) -> Space {
        Space {
            free: vec![Free {
                x: 0.0,
                y: 0.0,
                w,
                h,
            }],
        }
    }

    /// The best place for a block `w` by `h`: the free rectangle it fits
    /// tightest along its shorter leftover side, lowest and leftmost on a tie.
    fn best(&self, w: f64, h: f64) -> Option<(f64, Free)> {
        let mut best: Option<(f64, f64, Free)> = None;
        for f in &self.free {
            if w <= f.w + 1e-9 && h <= f.h + 1e-9 {
                let short = (f.w - w).min(f.h - h);
                let long = (f.w - w).max(f.h - h);
                let better = match best {
                    None => true,
                    Some((s, l, b)) => (short, long, f.y, f.x) < (s, l, b.y, b.x),
                };
                if better {
                    best = Some((short, long, *f));
                }
            }
        }
        best.map(|(s, _, f)| (s, f))
    }

    fn take(&mut self, used: Free) {
        let mut next = Vec::with_capacity(self.free.len() + 4);
        for f in &self.free {
            if f.overlaps(&used) {
                next.extend(f.split(&used));
            } else {
                next.push(*f);
            }
        }
        // Drop any rectangle another holds; of two the same, keep the first.
        let mut kept: Vec<Free> = Vec::with_capacity(next.len());
        for (i, f) in next.iter().enumerate() {
            let inside = next
                .iter()
                .enumerate()
                .any(|(j, g)| j != i && g.contains(f) && (!f.contains(g) || j < i));
            if !inside {
                kept.push(*f);
            }
        }
        self.free = kept;
    }
}

/// Where a blank goes in a sheet's free space, and whether turned: the way
/// round that leaves the least over on the shorter side, flat on a tie.
fn choose(space: &Space, item: &Item, g: f64) -> Option<(Free, bool)> {
    let flat = space.best(item.w + g, item.h + g);
    let turned = space.best(item.h + g, item.w + g);
    match (flat, turned) {
        (Some(a), Some(b)) if b.0 < a.0 => Some((b.1, true)),
        (Some(a), _) => Some((a.1, false)),
        (None, Some(b)) => Some((b.1, true)),
        (None, None) => None,
    }
}

/// Lay every blank of `pieces` onto sheets of `stock`. Templates are skipped.
pub fn nest(pieces: &[Piece], stock: Stock) -> Result<Nest> {
    let (uw, uh) = stock.usable();
    let mut items = Vec::new();
    for (i, piece) in pieces.iter().enumerate() {
        if piece.template {
            continue;
        }
        let mut pattern = piece.pattern.clone();
        pattern.turn_to_fit();
        let b = pattern.bounds();
        let (w, h) = (b.width(), b.height());
        let fits = (w <= uw && h <= uh) || (h <= uw && w <= uh);
        if !fits {
            return Err(Error::invalid(
                "nest",
                format!(
                    "{} needs {:.0} x {:.0}, more than the {:.0} x {:.0} a sheet leaves inside its margin",
                    pattern.name, w, h, uw, uh
                ),
            ));
        }
        for copy in 0..piece.quantity {
            items.push(Item {
                piece: i,
                copy,
                pattern: pattern.clone(),
                w,
                h,
            });
        }
    }
    items.sort_by(|a, b| {
        (b.w * b.h)
            .total_cmp(&(a.w * a.h))
            .then(b.w.total_cmp(&a.w))
    });

    // Each blank takes its own size plus the gap; the space is widened by one
    // gap so a blank may run right up to the margin.
    let g = stock.gap;
    let mut sheets: Vec<(Sheet, Space)> = Vec::new();
    for item in items {
        let mut spot = None;
        for (n, (_, space)) in sheets.iter().enumerate() {
            if let Some((f, t)) = choose(space, &item, g) {
                spot = Some((n, f, t));
                break;
            }
        }
        let (n, f, turned) = match spot {
            Some(s) => s,
            None => {
                let space = Space::new(uw + g, uh + g);
                let (f, t) = choose(&space, &item, g).expect("checked to fit a sheet");
                sheets.push((Sheet::default(), space));
                (sheets.len() - 1, f, t)
            }
        };
        let (w, h) = if turned {
            (item.h, item.w)
        } else {
            (item.w, item.h)
        };
        let (sheet, space) = &mut sheets[n];
        put(sheet, &item, turned, p2(f.x, f.y), stock);
        space.take(Free {
            x: f.x,
            y: f.y,
            w: w + g,
            h: h + g,
        });
    }
    Ok(Nest {
        stock,
        sheets: sheets
            .into_iter()
            .map(|(mut sheet, space)| {
                sheet.offcut = space
                    .free
                    .iter()
                    .map(|f| ((f.w - g).max(0.0), (f.h - g).max(0.0)))
                    .filter(|(w, h)| *w > 0.0 && *h > 0.0)
                    .max_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)));
                sheet
            })
            .collect(),
    })
}

fn put(sheet: &mut Sheet, item: &Item, turned: bool, at: P2, stock: Stock) {
    let mut p = item.pattern.clone();
    if turned {
        p.rotate(90.0);
        p.to_origin();
    }
    p.translate(at + p2(stock.margin, stock.margin));
    sheet.placements.push(Placement {
        piece: item.piece,
        copy: item.copy,
        pattern: p,
        turned,
    });
}

/// The sheet's own outline, for drawing.
pub fn sheet_outline(stock: Stock) -> Pattern {
    Pattern::rectangle("sheet", stock.width, stock.height)
}

/// The area a sheet covers, for drawing it with its blanks.
pub fn sheet_bounds(stock: Stock) -> Bounds {
    Bounds {
        min: P2::default(),
        max: p2(stock.width, stock.height),
    }
}
