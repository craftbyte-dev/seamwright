//! Nesting blanks on stock sheets.
//!
//! Each blank is first turned into its smallest rectangle, then the
//! rectangles are packed onto sheets in shelves: tallest first, along the
//! sheet until a shelf is full, then a new shelf above it. A blank may turn
//! a quarter turn to fit a shelf. Rectangles waste the corners round curved
//! blanks, but they cut on any table and leave straight offcuts.

use crate::error::{Error, Result};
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
        if !(width > 0.0 && height > 0.0) {
            return Err(Error::invalid(
                "sheet",
                "width and height must be above zero",
            ));
        }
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

struct Shelf {
    y: f64,
    height: f64,
    x: f64,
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
        b.h.min(b.w)
            .total_cmp(&a.h.min(a.w))
            .then(b.w.total_cmp(&a.w))
    });

    let mut sheets: Vec<(Sheet, Vec<Shelf>)> = Vec::new();
    for item in items {
        let mut placed = false;
        'sheets: for (sheet, shelves) in sheets.iter_mut() {
            for shelf in shelves.iter_mut() {
                if let Some(turned) = orientation(&item, shelf.height, uw - shelf.x) {
                    put(sheet, &item, turned, p2(shelf.x, shelf.y), stock);
                    shelf.x += if turned { item.h } else { item.w } + stock.gap;
                    placed = true;
                    break 'sheets;
                }
            }
            let top = shelves.last().map_or(0.0, |s| s.y + s.height + stock.gap);
            if let Some(turned) = orientation(&item, uh - top, uw) {
                let height = if turned { item.w } else { item.h };
                put(sheet, &item, turned, p2(0.0, top), stock);
                shelves.push(Shelf {
                    y: top,
                    height,
                    x: (if turned { item.h } else { item.w }) + stock.gap,
                });
                placed = true;
                break;
            }
        }
        if !placed {
            let mut sheet = Sheet::default();
            let turned = orientation(&item, uh, uw).expect("checked to fit a sheet");
            let height = if turned { item.w } else { item.h };
            put(&mut sheet, &item, turned, p2(0.0, 0.0), stock);
            let shelf = Shelf {
                y: 0.0,
                height,
                x: (if turned { item.h } else { item.w }) + stock.gap,
            };
            sheets.push((sheet, vec![shelf]));
        }
    }
    Ok(Nest {
        stock,
        sheets: sheets.into_iter().map(|(s, _)| s).collect(),
    })
}

/// Whether the item goes in a space as it lies, turned, or not at all. Lying
/// flat, long side along the shelf, is tried first.
fn orientation(item: &Item, height: f64, width: f64) -> Option<bool> {
    let eps = 1e-9;
    if item.h <= height + eps && item.w <= width + eps {
        Some(false)
    } else if item.w <= height + eps && item.h <= width + eps {
        Some(true)
    } else {
        None
    }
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
