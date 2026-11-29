#[cfg(feature = "const-generic-wrap")]
use const_generic_wrap::*;
use std::marker::{Copy, PhantomData};

use crate::{hex::shapes::*, lattice_abstract::shapes::*};

/// Offset based coordinates for hex graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct HexOffset(Offset);

impl HexOffset {
    /// Creates a new offset.
    pub fn new(x: usize, y: usize) -> Self {
        Self(Offset {
            horizontal: x,
            vertical: y,
        })
    }

    /// horizontal
    pub fn horizontal(&self) -> usize {
        self.0.horizontal()
    }

    /// vertical
    pub fn vertical(&self) -> usize {
        self.0.vertical()
    }
}

impl Coordinate for HexOffset {}
/// Defines wheter the hex graph is `flat-top` or `point-top` and is odd or even.
pub trait HexOffsetShapeBase: Clone {
    type Axis: Axis;
    fn move_coord(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Result<HexOffset, ()>;
}

/// Defines wheter the hex graph, which is looped in E-W Direction, is `flat-top` or `point-top` and is odd or even.
pub trait HexOffsetShapeBaseLoopEW: HexOffsetShapeBase {
    /// Check the size of the shape. See [`Shape::validate`].
    #[inline]
    fn validate_lew(_horizontal: usize, _vertical: usize) {}
    fn move_coord_lew(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Result<HexOffset, ()>;
}

impl HexOffsetShapeBase for OddR {
    type Axis = AxisR;

    fn move_coord(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDR,
    ) -> Result<HexOffset, ()> {
        move_coord_r(horizontal, vertical, coord, dir, 0)
    }
}

impl HexOffsetShapeBaseLoopEW for OddR {
    fn move_coord_lew(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDR,
    ) -> Result<HexOffset, ()> {
        move_coord_r_lew(horizontal, vertical, coord, dir, 0)
    }
}

impl HexOffsetShapeBase for EvenR {
    type Axis = AxisR;

    fn move_coord(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDR,
    ) -> Result<HexOffset, ()> {
        move_coord_r(horizontal, vertical, coord, dir, 1)
    }
}

impl HexOffsetShapeBaseLoopEW for EvenR {
    fn move_coord_lew(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDR,
    ) -> Result<HexOffset, ()> {
        move_coord_r_lew(horizontal, vertical, coord, dir, 1)
    }
}

fn move_coord_r(
    horizontal: usize,
    vertical: usize,
    coord: HexOffset,
    dir: AxisDR,
    flag: usize,
) -> Result<HexOffset, ()> {
    let o = coord.0;
    match (dir, o.vertical() & 1 == flag) {
        (AxisDR::E, _) => o.add_x(1).check_x(horizontal),
        (AxisDR::W, _) => o.sub_x(1),
        (AxisDR::NE, true) | (AxisDR::NW, false) => o.add_y(1).check_y(vertical),
        (AxisDR::SE, true) | (AxisDR::SW, false) => o.sub_y(1),
        (AxisDR::NE, false) => o
            .add_x(1)
            .check_x(horizontal)
            .and_then(|o| o.add_y(1).check_y(vertical)),
        (AxisDR::SE, false) => o.add_x(1).check_x(horizontal).and_then(|o| o.sub_y(1)),
        (AxisDR::SW, true) => o.sub_x(1).and_then(|o| o.sub_y(1)),
        (AxisDR::NW, true) => o.sub_x(1).and_then(|o| o.add_y(1).check_y(vertical)),
    }
    .map(HexOffset)
    .ok_or(())
}

fn move_coord_r_lew(
    horizontal: usize,
    vertical: usize,
    coord: HexOffset,
    dir: AxisDR,
    flag: usize,
) -> Result<HexOffset, ()> {
    let o = coord.0;
    match (dir, o.vertical() & 1 == flag) {
        (AxisDR::E, _) => Some(o.add_x(1).check_x(horizontal).unwrap_or_else(|| o.set_x(0))),
        (AxisDR::W, _) => Some(o.sub_x(1).unwrap_or_else(|| o.set_x(horizontal - 1))),
        (AxisDR::NE, true) | (AxisDR::NW, false) => o.add_y(1).check_y(vertical),
        (AxisDR::SE, true) | (AxisDR::SW, false) => o.sub_y(1),
        (AxisDR::NE, false) => o
            .add_x(1)
            .check_x(horizontal)
            .unwrap_or_else(|| o.set_x(0))
            .add_y(1)
            .check_y(vertical),
        (AxisDR::SE, false) => o
            .add_x(1)
            .check_x(horizontal)
            .unwrap_or_else(|| o.set_x(0))
            .sub_y(1),
        (AxisDR::SW, true) => o
            .sub_x(1)
            .unwrap_or_else(|| o.set_x(horizontal - 1))
            .sub_y(1),
        (AxisDR::NW, true) => o
            .sub_x(1)
            .unwrap_or_else(|| o.set_x(horizontal - 1))
            .add_y(1)
            .check_y(vertical),
    }
    .map(HexOffset)
    .ok_or(())
}

impl HexOffsetShapeBase for OddQ {
    type Axis = AxisQ;

    fn move_coord(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDQ,
    ) -> Result<HexOffset, ()> {
        move_coord_q(horizontal, vertical, coord, dir, 0)
    }
}

impl HexOffsetShapeBaseLoopEW for OddQ {
    fn validate_lew(horizontal: usize, _vertical: usize) {
        crate::hex::shapes::validate_flat_top_loop_ew(horizontal);
    }

    fn move_coord_lew(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDQ,
    ) -> Result<HexOffset, ()> {
        move_coord_q_lew(horizontal, vertical, coord, dir, 0)
    }
}

impl HexOffsetShapeBase for EvenQ {
    type Axis = AxisQ;

    fn move_coord(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDQ,
    ) -> Result<HexOffset, ()> {
        move_coord_q(horizontal, vertical, coord, dir, 1)
    }
}

impl HexOffsetShapeBaseLoopEW for EvenQ {
    fn validate_lew(horizontal: usize, _vertical: usize) {
        crate::hex::shapes::validate_flat_top_loop_ew(horizontal);
    }

    fn move_coord_lew(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: AxisDQ,
    ) -> Result<HexOffset, ()> {
        move_coord_q_lew(horizontal, vertical, coord, dir, 1)
    }
}

impl<T, A> HexOffsetShapeBase for DirectedMarker<T>
where
    T: HexOffsetShapeBase<Axis = A>,
    A: Axis,
    A::Direction: Axis<Direction = A::Direction>,
{
    type Axis = <T::Axis as Axis>::Direction;

    fn move_coord(
        horizontal: usize,
        vertical: usize,
        coord: HexOffset,
        dir: Self::Axis,
    ) -> Result<HexOffset, ()> {
        T::move_coord(horizontal, vertical, coord, dir)
    }
}

/// Move for flat-top offset coordinate.
/// `shifted` is whether the column is shoved (half a hex) to the north,
/// i.e. `(x + flag)` is odd (`flag` is 0 for odd-q and 1 for even-q).
#[inline]
fn move_q(o: Offset, dir: AxisDQ, shifted: bool, vertical: usize) -> Option<(Wx, Offset)> {
    let y_up = |o: Offset| o.add_y(1).check_y(vertical);
    Some(match (dir, shifted) {
        (AxisDQ::N, _) => (Wx::Stay, y_up(o)?),
        (AxisDQ::S, _) => (Wx::Stay, o.sub_y(1)?),
        (AxisDQ::NE, true) => (Wx::Inc, y_up(o)?),
        (AxisDQ::NE, false) | (AxisDQ::SE, true) => (Wx::Inc, o),
        (AxisDQ::SE, false) => (Wx::Inc, o.sub_y(1)?),
        (AxisDQ::NW, true) => (Wx::Dec, y_up(o)?),
        (AxisDQ::NW, false) | (AxisDQ::SW, true) => (Wx::Dec, o),
        (AxisDQ::SW, false) => (Wx::Dec, o.sub_y(1)?),
    })
}

/// Horizontal step of a move.
#[derive(Clone, Copy)]
enum Wx {
    Stay,
    Inc,
    Dec,
}

fn move_coord_q(
    horizontal: usize,
    vertical: usize,
    coord: HexOffset,
    dir: AxisDQ,
    flag: usize,
) -> Result<HexOffset, ()> {
    let o = coord.0;
    let (wx, o) = move_q(o, dir, o.horizontal() & 1 != flag, vertical).ok_or(())?;
    match wx {
        Wx::Stay => Some(o),
        Wx::Inc => o.add_x(1).check_x(horizontal),
        Wx::Dec => o.sub_x(1),
    }
    .map(HexOffset)
    .ok_or(())
}

/// Flat-top hex looped in E-W direction.
///
/// # Panics
///
/// `horizontal` must be even. It is checked in [`HexOffsetShapeBaseLoopEW::validate_lew`].
fn move_coord_q_lew(
    horizontal: usize,
    vertical: usize,
    coord: HexOffset,
    dir: AxisDQ,
    flag: usize,
) -> Result<HexOffset, ()> {
    debug_assert!(horizontal & 1 == 0);
    let o = coord.0;
    let (wx, o) = move_q(o, dir, o.horizontal() & 1 != flag, vertical).ok_or(())?;
    Ok(HexOffset(match wx {
        Wx::Stay => o,
        Wx::Inc => o.add_x(1).check_x(horizontal).unwrap_or_else(|| o.set_x(0)),
        Wx::Dec => o.sub_x(1).unwrap_or_else(|| o.set_x(horizontal - 1)),
    }))
}

/// Shapes for hex graph with offset-based coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HexOffsetShape<ShapeBase, Loop, H = usize, V = usize> {
    h: H,
    v: V,
    l: PhantomData<fn() -> Loop>,
    t: PhantomData<fn() -> ShapeBase>,
}

impl<B, L, H, V> HexOffsetShape<B, L, H, V>
where
    H: Into<usize> + Copy,
    V: Into<usize> + Copy,
{
    /// Create a new shape.
    pub fn new(h: H, v: V) -> Self {
        Self {
            h,
            v,
            l: PhantomData,
            t: PhantomData,
        }
    }
}

/// Shapes for hex graph with offset-based coordinate with const size. This is ZST.
#[cfg(feature = "const-generic-wrap")]
pub type ConstHexOffsetShape<T, L, const H: usize, const V: usize> =
    HexOffsetShape<T, L, WrapUSIZE<H>, WrapUSIZE<V>>;

#[cfg(feature = "const-generic-wrap")]
impl<T, L, const H: usize, const V: usize> Default for ConstHexOffsetShape<T, L, H, V> {
    fn default() -> Self {
        Self::new(WrapUSIZE::<H>, WrapUSIZE::<V>)
    }
}

// SAFETY: upholds the rules in `Shape`'s safety section. They are checked by `tests/shape_invariants.rs`.
unsafe impl<B, H, V> Shape for HexOffsetShape<B, (), H, V>
where
    B: HexOffsetShapeBase,
    H: Into<usize> + Copy,
    V: Into<usize> + Copy,
{
    type Axis = B::Axis;
    type Coordinate = HexOffset;
    type OffsetConvertError = ();
    type CoordinateMoveError = ();

    fn horizontal(&self) -> usize {
        self.h.into()
    }

    fn vertical(&self) -> usize {
        self.v.into()
    }

    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError> {
        let offset = coord.0;
        if offset.horizontal() < self.horizontal() && offset.vertical() < self.vertical() {
            Ok(offset)
        } else {
            Err(())
        }
    }

    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        HexOffset(offset)
    }

    unsafe fn to_offset_unchecked(&self, coord: Self::Coordinate) -> Offset {
        coord.0
    }

    fn horizontal_edge_size(&self, _axis: Self::Axis) -> usize {
        self.horizontal()
    }

    fn vertical_edge_size(&self, _axis: Self::Axis) -> usize {
        self.vertical()
    }

    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError> {
        B::move_coord(self.horizontal(), self.vertical(), coord, dir)
    }

    #[inline]
    fn move_offset(
        &self,
        offset: Offset,
        dir: &<Self::Axis as Axis>::Direction,
    ) -> Result<Offset, Self::CoordinateMoveError> {
        // Coordinate is the offset itself.
        B::move_coord(self.horizontal(), self.vertical(), HexOffset(offset), dir.clone()).map(|c| c.0)
    }
}

// SAFETY: upholds the rules in `Shape`'s safety section. They are checked by `tests/shape_invariants.rs`.
unsafe impl<B, H, V> Shape for HexOffsetShape<B, LoopEW, H, V>
where
    B: HexOffsetShapeBaseLoopEW,
    H: Into<usize> + Copy,
    V: Into<usize> + Copy,
{
    type Axis = B::Axis;
    type Coordinate = HexOffset;
    type OffsetConvertError = ();
    type CoordinateMoveError = ();

    fn horizontal(&self) -> usize {
        self.h.into()
    }

    fn vertical(&self) -> usize {
        self.v.into()
    }

    fn validate(&self) {
        B::validate_lew(self.horizontal(), self.vertical());
    }

    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError> {
        let offset = coord.0;
        if offset.horizontal() < self.horizontal() && offset.vertical() < self.vertical() {
            Ok(offset)
        } else {
            Err(())
        }
    }

    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        HexOffset(offset)
    }

    unsafe fn to_offset_unchecked(&self, coord: Self::Coordinate) -> Offset {
        coord.0
    }

    fn horizontal_edge_size(&self, _axis: Self::Axis) -> usize {
        self.horizontal()
    }

    fn vertical_edge_size(&self, _axis: Self::Axis) -> usize {
        self.vertical()
    }

    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError> {
        B::move_coord_lew(self.horizontal(), self.vertical(), coord, dir)
    }

    #[inline]
    fn move_offset(
        &self,
        offset: Offset,
        dir: &<Self::Axis as Axis>::Direction,
    ) -> Result<Offset, Self::CoordinateMoveError> {
        // Coordinate is the offset itself.
        B::move_coord_lew(self.horizontal(), self.vertical(), HexOffset(offset), dir.clone()).map(|c| c.0)
    }
}
