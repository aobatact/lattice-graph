/*!
Hex Graph whose left and right sides (or top and bottom sides) are mirrored.

The rows of [`MirrorR`] (pointy-top) alternate between short ones with `h - 1` hexes and
long ones with `h` hexes, so the left side and the right side of the graph look the same.
The first row (`v = 0`) is short.
[`MirrorQ`] (flat-top) is the same with the columns.

```text
MirrorR with h = 3, v = 2

v = 1  c - d - e
        \ / \ /
v = 0    a - b
```

The node weights are stored in a rectangle, so the shape pairs a short row and a long row
into one row of the storage. Therefore, the number of rows (`v` for [`MirrorR`]) or
columns (`h` for [`MirrorQ`]) must be even.
Because of this, [`Shape::horizontal`] and [`Shape::vertical`] are the size of the storage,
not the size of the graph. Use [`MirrorShape::h`] and [`MirrorShape::v`] for the latter.

The coordinate is [`DoubleCoord`], doubled horizontally for [`MirrorR`] and vertically for [`MirrorQ`].
For [`MirrorR`], the coordinates of the example above are
`a = (1, 0)`, `b = (3, 0)`, `c = (0, 1)`, `d = (2, 1)` and `e = (4, 1)`.
*/

use crate::hex::double_coord::DoubleCoord;
use crate::hex::shapes::{AxisDQ, AxisDR, AxisQ, AxisR, RQ};
use crate::lattice_abstract::shapes::{Axis, Offset, Shape};
use crate::lattice_abstract::LatticeGraph;
#[cfg(feature = "const-generic-wrap")]
use const_generic_wrap::WrapUSIZE;
use std::marker::PhantomData;

/// Pointy-top mirrored hex shape. The rows alternate between short and long ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MirrorR {}
impl RQ for MirrorR {
    const IS_FLAT_TOP: bool = false;
}

/// Flat-top mirrored hex shape. The columns alternate between short and long ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MirrorQ {}
impl RQ for MirrorQ {
    const IS_FLAT_TOP: bool = true;
}

mod sealed {
    use super::*;

    /// A base of [`MirrorShape`]: [`MirrorR`] or [`MirrorQ`].
    /// It is sealed, because the `unsafe impl Shape` of [`MirrorShape`] relies on it.
    pub trait MirrorShapeBase: RQ + Clone {
        type Axis: Axis;
        /// Move in doubled coordinates. `None` if it goes below zero.
        fn step(coord: DoubleCoord, dir: <Self::Axis as Axis>::Direction) -> Option<DoubleCoord>;
    }

    #[inline]
    fn add(coord: DoubleCoord, dh: isize, dv: isize) -> Option<DoubleCoord> {
        Some(DoubleCoord::new(
            coord.h.checked_add_signed(dh)?,
            coord.v.checked_add_signed(dv)?,
        ))
    }

    impl MirrorShapeBase for MirrorR {
        type Axis = AxisR;
        #[inline]
        fn step(coord: DoubleCoord, dir: AxisDR) -> Option<DoubleCoord> {
            let (dh, dv) = match dir {
                AxisDR::NE => (1, 1),
                AxisDR::E => (2, 0),
                AxisDR::SE => (1, -1),
                AxisDR::SW => (-1, -1),
                AxisDR::W => (-2, 0),
                AxisDR::NW => (-1, 1),
            };
            add(coord, dh, dv)
        }
    }

    impl MirrorShapeBase for MirrorQ {
        type Axis = AxisQ;
        #[inline]
        fn step(coord: DoubleCoord, dir: AxisDQ) -> Option<DoubleCoord> {
            let (dh, dv) = match dir {
                AxisDQ::N => (0, 2),
                AxisDQ::NE => (1, 1),
                AxisDQ::SE => (1, -1),
                AxisDQ::S => (0, -2),
                AxisDQ::SW => (-1, -1),
                AxisDQ::NW => (-1, 1),
            };
            add(coord, dh, dv)
        }
    }
}
use sealed::MirrorShapeBase;

/// Shape of a mirrored hex graph. See the [module documentation](self).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MirrorShape<B, H = usize, V = usize> {
    h: H,
    v: V,
    b: PhantomData<fn() -> B>,
}

impl<B, H, V> MirrorShape<B, H, V> {
    /// Creates a new shape.
    ///
    /// For [`MirrorR`], `h` is the number of hexes in the long rows and `v` is the number of rows.
    /// For [`MirrorQ`], `h` is the number of columns and `v` is the number of hexes in the long columns.
    ///
    /// Building a graph panics if the number of rows ([`MirrorR`]) or columns ([`MirrorQ`]) is odd.
    pub fn new(h: H, v: V) -> Self {
        Self {
            h,
            v,
            b: PhantomData,
        }
    }
}

impl<B, H: Clone + Into<usize>, V: Clone + Into<usize>> MirrorShape<B, H, V> {
    /// The width of the graph in hexes: the number of hexes in the long rows for [`MirrorR`],
    /// and the number of columns for [`MirrorQ`].
    pub fn h(&self) -> usize {
        self.h.clone().into()
    }

    /// The height of the graph in hexes: the number of rows for [`MirrorR`],
    /// and the number of hexes in the long columns for [`MirrorQ`].
    pub fn v(&self) -> usize {
        self.v.clone().into()
    }
}

/// Mirrored hex shape with const size. This is ZST.
#[cfg(feature = "const-generic-wrap")]
pub type ConstMirrorShape<B, const H: usize, const V: usize> =
    MirrorShape<B, WrapUSIZE<H>, WrapUSIZE<V>>;

#[cfg(feature = "const-generic-wrap")]
impl<B, const H: usize, const V: usize> Default for ConstMirrorShape<B, H, V> {
    fn default() -> Self {
        Self::new(WrapUSIZE::<H>, WrapUSIZE::<V>)
    }
}

/// Hex graph with mirrored sides. See the [module documentation](self).
pub type HexGraph<N, E, B = MirrorR, H = usize, V = usize> =
    LatticeGraph<N, E, MirrorShape<B, H, V>>;

/// Hex graph with mirrored sides. The size is const fixed.
#[cfg(feature = "const-generic-wrap")]
pub type HexGraphConst<N, E, B, const H: usize, const V: usize> =
    LatticeGraph<N, E, ConstMirrorShape<B, H, V>>;

impl<B: MirrorShapeBase, H: Clone + Into<usize>, V: Clone + Into<usize>> MirrorShape<B, H, V> {
    /// `(across, along)`: the sizes swapped so that the rows are always alternating.
    /// `across` is the number of hexes in the long rows, `along` is the number of rows.
    #[inline]
    fn sizes(&self) -> (usize, usize) {
        if B::IS_FLAT_TOP {
            (self.v(), self.h())
        } else {
            (self.h(), self.v())
        }
    }

    /// `(across, along)` of the coordinate, in the same order as [`Self::sizes`].
    #[inline]
    fn split(coord: DoubleCoord) -> (usize, usize) {
        if B::IS_FLAT_TOP {
            (coord.v, coord.h)
        } else {
            (coord.h, coord.v)
        }
    }

    #[inline]
    fn join(across: usize, along: usize) -> DoubleCoord {
        if B::IS_FLAT_TOP {
            DoubleCoord::new(along, across)
        } else {
            DoubleCoord::new(across, along)
        }
    }
}

// SAFETY: upholds the rules in `Shape`'s safety section. They are checked by `tests/shape_invariants.rs`.
//
// A storage row (or column for `MirrorQ`) `p` holds the short row `2p` in `0..across - 1`,
// followed by the long row `2p + 1` in `across - 1..2 * across - 1`.
unsafe impl<B, H, V> Shape for MirrorShape<B, H, V>
where
    B: MirrorShapeBase,
    H: Clone + Into<usize>,
    V: Clone + Into<usize>,
{
    type Axis = B::Axis;

    type Coordinate = DoubleCoord;

    type OffsetConvertError = ();

    type CoordinateMoveError = ();

    fn horizontal(&self) -> usize {
        let (across, along) = self.sizes();
        if B::IS_FLAT_TOP {
            along / 2
        } else {
            (2 * across).saturating_sub(1)
        }
    }

    fn vertical(&self) -> usize {
        let (across, along) = self.sizes();
        if B::IS_FLAT_TOP {
            (2 * across).saturating_sub(1)
        } else {
            along / 2
        }
    }

    fn validate(&self) {
        let (_, along) = self.sizes();
        assert!(
            along & 1 == 0,
            "mirrored hex graph needs an even number of {}, but got {}",
            if B::IS_FLAT_TOP { "columns" } else { "rows" },
            along
        );
    }

    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError> {
        let (across, along) = Self::split(coord);
        let (n, rows) = self.sizes();
        // The short rows (even `along`) have odd `across`, and the long rows have even `across`.
        if (across ^ along) & 1 == 0 || along >= rows / 2 * 2 {
            return Err(());
        }
        let k = across / 2;
        let (i, p) = if along & 1 == 0 {
            // short row
            if k + 1 >= n {
                return Err(());
            }
            (k, along / 2)
        } else {
            // long row
            if k >= n {
                return Err(());
            }
            (n - 1 + k, along / 2)
        };
        Ok(if B::IS_FLAT_TOP {
            Offset::new(p, i)
        } else {
            Offset::new(i, p)
        })
    }

    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        let (n, _) = self.sizes();
        let (i, p) = if B::IS_FLAT_TOP {
            (offset.vertical, offset.horizontal)
        } else {
            (offset.horizontal, offset.vertical)
        };
        if i + 1 < n {
            Self::join(2 * i + 1, 2 * p)
        } else {
            Self::join(2 * (i + 1 - n), 2 * p + 1)
        }
    }

    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError> {
        let target = B::step(coord, dir).ok_or(())?;
        self.to_offset(target).map(|_| target)
    }

    fn is_neighbor(&self, a: Self::Coordinate, b: Self::Coordinate) -> bool {
        if self.to_offset(a).is_err() || self.to_offset(b).is_err() {
            return false;
        }
        let (a_across, a_along) = Self::split(a);
        let (b_across, b_along) = Self::split(b);
        let (dif_across, dif_along) = (a_across.abs_diff(b_across), a_along.abs_diff(b_along));
        // The neighbors are at (2, 0) and (1, 1).
        dif_along <= 1 && dif_across + dif_along == 2
    }
}
