//! Square graph using Abstract Lattice Graph.
//! Use this for directed graph or square with diagonal direction graph.

use super::*;
use petgraph::{Directed, Undirected};

/// Undirected Square Graph based on [`LatticeGraph`].
pub type UndirectedSquareGraph<N, E> = LatticeGraph<N, E, SquareShape>;
#[deprecated = "use `UndirectedSquareGraph` instead"]
pub type SquareGraphAbstractx<N, E> = UndirectedSquareGraph<N, E>;
/// Directed Square Graph based on [`LatticeGraph`].
pub type DirectedSquareGraph<N, E> = LatticeGraph<N, E, SquareShape<Directed>>;
/// Undirected Square Graph with edge to diagonal direction.
pub type DiagonalSquareGraph<N, E> = LatticeGraph<N, E, SquareDiagonalShape>;
/// Directed Square Graph with edge to diagonal direction.
pub type DirectedDiagonalSquareGraph<N, E> = LatticeGraph<N, E, SquareDiagonalShape<Directed>>;

/// Axis for square graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SquareAxis {
    X = 0,
    Y = 1,
}

impl Axis for SquareAxis {
    const COUNT: usize = 2;
    const DIRECTED: bool = false;
    type Direction = DirectedSquareAxis;
    const UNDIRECTED_COUNT: usize = if Self::DIRECTED {
        Self::COUNT
    } else {
        Self::COUNT * 2
    };

    #[inline(always)]
    fn to_index(&self) -> usize {
        *self as usize
    }

    #[inline]
    unsafe fn from_index_unchecked(index: usize) -> Self {
        match index {
            0 => SquareAxis::X,
            1 => SquareAxis::Y,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    #[inline]
    fn from_index(index: usize) -> Option<Self>
    where
        Self: Sized,
    {
        match index {
            0 => Some(SquareAxis::X),
            1 => Some(SquareAxis::Y),
            _ => None,
        }
    }

    #[inline]
    fn forward(self) -> Self::Direction {
        match self {
            SquareAxis::X => DirectedSquareAxis::X,
            SquareAxis::Y => DirectedSquareAxis::Y,
        }
    }

    #[inline]
    fn backward(self) -> Self::Direction {
        match self {
            SquareAxis::X => DirectedSquareAxis::RX,
            SquareAxis::Y => DirectedSquareAxis::RY,
        }
    }

    #[inline]
    fn from_direction(dir: Self::Direction) -> Self {
        match dir {
            DirectedSquareAxis::X | DirectedSquareAxis::RX => Self::X,
            DirectedSquareAxis::Y | DirectedSquareAxis::RY => Self::Y,
        }
    }

    #[inline]
    fn is_forward_direction(dir: &Self::Direction) -> bool {
        match dir {
            DirectedSquareAxis::X | DirectedSquareAxis::Y => true,
            DirectedSquareAxis::RX | DirectedSquareAxis::RY => false,
        }
    }

    #[inline]
    fn next_direction(dir: &Self::Direction) -> Option<Self::Direction>
    where
        Self::Direction: Sized,
    {
        match dir {
            DirectedSquareAxis::X => Some(DirectedSquareAxis::Y),
            DirectedSquareAxis::Y => Some(DirectedSquareAxis::RX),
            DirectedSquareAxis::RX => Some(DirectedSquareAxis::RY),
            DirectedSquareAxis::RY => None,
        }
    }
}

/// Offset for square lattice graph.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct SquareOffset(pub Offset);

impl PartialEq<(usize, usize)> for SquareOffset {
    #[inline(always)]
    fn eq(&self, other: &(usize, usize)) -> bool {
        self.0.horizontal == other.0 && self.0.vertical == other.1
    }
}

impl From<(usize, usize)> for SquareOffset {
    #[inline(always)]
    fn from(x: (usize, usize)) -> Self {
        SquareOffset(Offset {
            horizontal: x.0,
            vertical: x.1,
        })
    }
}

impl Coordinate for SquareOffset {}

#[derive(Debug, Clone, Copy)]
/// Shape for Square Graph.
pub struct SquareShape<E = Undirected> {
    h: usize,
    v: usize,
    e: PhantomData<E>,
}

impl<E> SquareShape<E> {
    /// Create a new graph.
    #[inline]
    pub fn new(h: usize, v: usize) -> Self {
        Self {
            h,
            v,
            e: PhantomData,
        }
    }
}

// Implemented manually because deriving them requires `E` (`Directed` / `Undirected`) to implement them.
macro_rules! impl_shape_traits {
    ($t:ident) => {
        impl<E> Default for $t<E> {
            fn default() -> Self {
                Self::new(0, 0)
            }
        }
        impl<E> PartialEq for $t<E> {
            #[inline]
            fn eq(&self, other: &Self) -> bool {
                self.h == other.h && self.v == other.v
            }
        }
        impl<E> Eq for $t<E> {}
        impl<E> PartialOrd for $t<E> {
            #[inline]
            fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl<E> Ord for $t<E> {
            #[inline]
            fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                (self.h, self.v).cmp(&(other.h, other.v))
            }
        }
        impl<E> core::hash::Hash for $t<E> {
            fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                self.h.hash(state);
                self.v.hash(state);
            }
        }
    };
}
impl_shape_traits!(SquareShape);
impl_shape_traits!(SquareDiagonalShape);

#[inline(always)]
fn range_check<S: Shape>(s: S, coord: SquareOffset) -> Result<Offset, ()> {
    if coord.0.horizontal < s.horizontal() && coord.0.vertical < s.vertical() {
        Ok(coord.0)
    } else {
        Err(())
    }
}

#[inline(always)]
fn move_coord<S: Shape>(
    s: S,
    coord: SquareOffset,
    dir: DirectedSquareAxis,
) -> Result<SquareOffset, ()> {
    let Offset {
        horizontal: h,
        vertical: v,
    } = coord.0;

    let new_offset = match dir {
        DirectedSquareAxis::X => {
            let new_h = h + 1;
            if new_h < s.horizontal() {
                Some(Offset {
                    horizontal: new_h,
                    vertical: v,
                })
            } else {
                None
            }
        }
        DirectedSquareAxis::Y => {
            let new_v = v + 1;
            if new_v < s.vertical() {
                Some(Offset {
                    horizontal: h,
                    vertical: new_v,
                })
            } else {
                None
            }
        }
        DirectedSquareAxis::RX => {
            if h > 0 {
                Some(Offset {
                    horizontal: h - 1,
                    vertical: v,
                })
            } else {
                None
            }
        }
        DirectedSquareAxis::RY => {
            if v > 0 {
                Some(Offset {
                    horizontal: h,
                    vertical: v - 1,
                })
            } else {
                None
            }
        }
    };

    new_offset.map(SquareOffset).ok_or(())
}

// SAFETY: upholds the rules in `Shape`'s safety section. They are checked by `tests/shape_invariants.rs`.
unsafe impl Shape for SquareShape {
    type Axis = SquareAxis;
    type Coordinate = SquareOffset;
    type OffsetConvertError = ();
    type CoordinateMoveError = ();

    #[inline(always)]
    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, ()> {
        range_check(self, coord)
    }

    #[inline(always)]
    unsafe fn to_offset_unchecked(&self, coord: Self::Coordinate) -> Offset {
        coord.0
    }

    #[inline(always)]
    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        SquareOffset(offset)
    }

    #[inline(always)]
    fn horizontal(&self) -> usize {
        self.h
    }

    #[inline(always)]
    fn vertical(&self) -> usize {
        self.v
    }

    #[inline]
    fn horizontal_edge_size(&self, axis: Self::Axis) -> usize {
        let h = self.horizontal();
        match axis {
            SquareAxis::X => h - 1,
            SquareAxis::Y => h,
        }
    }

    #[inline]
    fn vertical_edge_size(&self, axis: Self::Axis) -> usize {
        let v = self.vertical();
        match axis {
            SquareAxis::X => v,
            SquareAxis::Y => v - 1,
        }
    }

    #[inline(always)]
    fn move_coord(&self, coord: SquareOffset, dir: DirectedSquareAxis) -> Result<SquareOffset, ()> {
        move_coord(self, coord, dir)
    }

    #[inline(always)]
    unsafe fn move_coord_unchecked(
        &self,
        coord: SquareOffset,
        dir: DirectedSquareAxis,
    ) -> SquareOffset {
        let Offset {
            horizontal: h,
            vertical: v,
        } = coord.0;

        let new_offset = match dir {
            DirectedSquareAxis::X => Offset {
                horizontal: h + 1,
                vertical: v,
            },
            DirectedSquareAxis::Y => Offset {
                horizontal: h,
                vertical: v + 1,
            },
            DirectedSquareAxis::RX => Offset {
                horizontal: h - 1,
                vertical: v,
            },
            DirectedSquareAxis::RY => Offset {
                horizontal: h,
                vertical: v - 1,
            },
        };

        SquareOffset(new_offset)
    }

    #[inline(always)]
    fn move_offset(&self, offset: Offset, dir: &DirectedSquareAxis) -> Result<Offset, ()> {
        let Offset {
            horizontal: h,
            vertical: v,
        } = offset;

        let new_offset = match *dir {
            DirectedSquareAxis::X => {
                let new_h = h + 1;
                if new_h < self.horizontal() {
                    Some(Offset {
                        horizontal: new_h,
                        vertical: v,
                    })
                } else {
                    None
                }
            }
            DirectedSquareAxis::Y => {
                let new_v = v + 1;
                if new_v < self.vertical() {
                    Some(Offset {
                        horizontal: h,
                        vertical: new_v,
                    })
                } else {
                    None
                }
            }
            DirectedSquareAxis::RX => {
                if h > 0 {
                    Some(Offset {
                        horizontal: h - 1,
                        vertical: v,
                    })
                } else {
                    None
                }
            }
            DirectedSquareAxis::RY => {
                if v > 0 {
                    Some(Offset {
                        horizontal: h,
                        vertical: v - 1,
                    })
                } else {
                    None
                }
            }
        };

        new_offset.ok_or(())
    }

    #[inline(always)]
    fn is_neighbor(&self, a: SquareOffset, b: SquareOffset) -> bool {
        range_check(self, a).is_ok() && range_check(self, b).is_ok() && is_neighbor(a, b)
    }

    #[inline(always)]
    fn get_direction(
        &self,
        source: SquareOffset,
        target: SquareOffset,
    ) -> Option<DirectedSquareAxis> {
        range_check(self, source).ok()?;
        range_check(self, target).ok()?;
        get_direction(source, target)
    }
}

/// Axis for directed square graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DirectedSquareAxis {
    /// X
    X = 0,
    /// Y
    Y = 1,
    /// Reverse X
    RX = 2,
    /// Reverse Y
    RY = 3,
}

impl Axis for DirectedSquareAxis {
    const COUNT: usize = 4;
    const DIRECTED: bool = true;
    type Direction = Self;

    #[inline(always)]
    fn to_index(&self) -> usize {
        *self as usize
    }

    #[inline(always)]
    fn from_index(index: usize) -> Option<Self> {
        Some(match index {
            0 => DirectedSquareAxis::X,
            1 => DirectedSquareAxis::Y,
            2 => DirectedSquareAxis::RX,
            3 => DirectedSquareAxis::RY,
            _ => return None,
        })
    }

    #[inline]
    fn forward(self) -> Self::Direction {
        self
    }

    #[inline]
    fn backward(self) -> Self::Direction {
        match self {
            DirectedSquareAxis::X => DirectedSquareAxis::RX,
            DirectedSquareAxis::Y => DirectedSquareAxis::RY,
            DirectedSquareAxis::RX => DirectedSquareAxis::X,
            DirectedSquareAxis::RY => DirectedSquareAxis::Y,
        }
    }

    #[inline]
    unsafe fn from_index_unchecked(index: usize) -> Self {
        match index {
            0 => DirectedSquareAxis::X,
            1 => DirectedSquareAxis::Y,
            2 => DirectedSquareAxis::RX,
            3 => DirectedSquareAxis::RY,
            _ => core::hint::unreachable_unchecked(),
        }
    }

    #[inline]
    fn from_direction(dir: Self::Direction) -> Self {
        dir
    }

}

// SAFETY: upholds the rules in `Shape`'s safety section. They are checked by `tests/shape_invariants.rs`.
unsafe impl Shape for SquareShape<petgraph::Directed> {
    type Axis = DirectedSquareAxis;
    type Coordinate = SquareOffset;
    type OffsetConvertError = ();
    type CoordinateMoveError = ();

    #[inline]
    fn horizontal(&self) -> usize {
        self.h
    }

    #[inline]
    fn vertical(&self) -> usize {
        self.v
    }

    #[inline]
    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError> {
        range_check(self, coord)
    }

    #[inline]
    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        SquareOffset(offset)
    }

    #[inline]
    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: DirectedSquareAxis,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError> {
        move_coord(self, coord, dir)
    }

    #[inline(always)]
    unsafe fn move_coord_unchecked(
        &self,
        coord: Self::Coordinate,
        dir: DirectedSquareAxis,
    ) -> Self::Coordinate {
        let Offset {
            horizontal: h,
            vertical: v,
        } = coord.0;

        let new_offset = match dir {
            DirectedSquareAxis::X => Offset {
                horizontal: h + 1,
                vertical: v,
            },
            DirectedSquareAxis::Y => Offset {
                horizontal: h,
                vertical: v + 1,
            },
            DirectedSquareAxis::RX => Offset {
                horizontal: h - 1,
                vertical: v,
            },
            DirectedSquareAxis::RY => Offset {
                horizontal: h,
                vertical: v - 1,
            },
        };

        SquareOffset(new_offset)
    }

    #[inline(always)]
    fn is_neighbor(&self, a: Self::Coordinate, b: Self::Coordinate) -> bool {
        range_check(self, a).is_ok() && range_check(self, b).is_ok() && is_neighbor(a, b)
    }

    #[inline(always)]
    fn get_direction(
        &self,
        source: Self::Coordinate,
        target: Self::Coordinate,
    ) -> Option<DirectedSquareAxis> {
        range_check(self, source).ok()?;
        range_check(self, target).ok()?;
        get_direction(source, target)
    }
}

#[inline(always)]
fn is_neighbor(a: SquareOffset, b: SquareOffset) -> bool {
    let Offset {
        horizontal: ah,
        vertical: av,
    } = a.0;
    let Offset {
        horizontal: bh,
        vertical: bv,
    } = b.0;

    let dh = bh as isize - ah as isize;
    let dv = bv as isize - av as isize;

    // Check if it's exactly one step in a cardinal direction
    (dh == 0 && dv.abs() == 1) || (dv == 0 && dh.abs() == 1)
}

#[inline(always)]
fn get_direction(source: SquareOffset, target: SquareOffset) -> Option<DirectedSquareAxis> {
    let Offset {
        horizontal: sh,
        vertical: sv,
    } = source.0;
    let Offset {
        horizontal: th,
        vertical: tv,
    } = target.0;

    let dh = th as isize - sh as isize;
    let dv = tv as isize - sv as isize;

    match (dh, dv) {
        (1, 0) => Some(DirectedSquareAxis::X),
        (0, 1) => Some(DirectedSquareAxis::Y),
        (-1, 0) => Some(DirectedSquareAxis::RX),
        (0, -1) => Some(DirectedSquareAxis::RY),
        _ => None,
    }
}

/// Axis for lattice graph with Square and Diagonal Edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SquareDiagonalAxis {
    N,
    NE,
    E,
    SE,
}

impl Axis for SquareDiagonalAxis {
    const COUNT: usize = 4;
    const DIRECTED: bool = false;
    const UNDIRECTED_COUNT: usize = if Self::DIRECTED {
        Self::COUNT
    } else {
        Self::COUNT * 2
    };
    type Direction = DirectedSquareDiagonalAxis;

    #[inline]
    fn to_index(&self) -> usize {
        match self {
            SquareDiagonalAxis::N => 0,
            SquareDiagonalAxis::NE => 1,
            SquareDiagonalAxis::E => 2,
            SquareDiagonalAxis::SE => 3,
        }
    }

    #[inline]
    fn from_index(index: usize) -> Option<Self>
    where
        Self: Sized,
    {
        Some(match index {
            0 => SquareDiagonalAxis::N,
            1 => SquareDiagonalAxis::NE,
            2 => SquareDiagonalAxis::E,
            3 => SquareDiagonalAxis::SE,
            _ => return None,
        })
    }

    #[inline]
    fn forward(self) -> Self::Direction {
        unsafe { DirectedSquareDiagonalAxis::from_index_unchecked(self.to_index()) }
    }

    #[inline]
    fn backward(self) -> Self::Direction {
        unsafe { DirectedSquareDiagonalAxis::from_index_unchecked(self.to_index() + 4) }
    }

    #[inline]
    fn from_direction(dir: Self::Direction) -> Self {
        unsafe {
            let i = dir.to_index();
            Self::from_index_unchecked(if i < 4 { i } else { i - 4 })
        }
    }
}

/// Axis for lattice graph with Square and Diagonal Edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DirectedSquareDiagonalAxis {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

impl Axis for DirectedSquareDiagonalAxis {
    const COUNT: usize = 8;
    const DIRECTED: bool = true;
    const UNDIRECTED_COUNT: usize = if Self::DIRECTED {
        Self::COUNT
    } else {
        Self::COUNT * 2
    };
    type Direction = Self;

    #[inline]
    fn to_index(&self) -> usize {
        match self {
            DirectedSquareDiagonalAxis::N => 0,
            DirectedSquareDiagonalAxis::NE => 1,
            DirectedSquareDiagonalAxis::E => 2,
            DirectedSquareDiagonalAxis::SE => 3,
            DirectedSquareDiagonalAxis::S => 4,
            DirectedSquareDiagonalAxis::SW => 5,
            DirectedSquareDiagonalAxis::W => 6,
            DirectedSquareDiagonalAxis::NW => 7,
        }
    }

    #[inline]
    unsafe fn from_index_unchecked(index: usize) -> Self {
        match index {
            0 => DirectedSquareDiagonalAxis::N,
            1 => DirectedSquareDiagonalAxis::NE,
            2 => DirectedSquareDiagonalAxis::E,
            3 => DirectedSquareDiagonalAxis::SE,
            4 => DirectedSquareDiagonalAxis::S,
            5 => DirectedSquareDiagonalAxis::SW,
            6 => DirectedSquareDiagonalAxis::W,
            7 => DirectedSquareDiagonalAxis::NW,
            _ => core::hint::unreachable_unchecked(),
        }
    }

    #[inline]
    fn from_index(index: usize) -> Option<Self> {
        Some(match index {
            0 => DirectedSquareDiagonalAxis::N,
            1 => DirectedSquareDiagonalAxis::NE,
            2 => DirectedSquareDiagonalAxis::E,
            3 => DirectedSquareDiagonalAxis::SE,
            4 => DirectedSquareDiagonalAxis::S,
            5 => DirectedSquareDiagonalAxis::SW,
            6 => DirectedSquareDiagonalAxis::W,
            7 => DirectedSquareDiagonalAxis::NW,
            _ => return None,
        })
    }

    #[inline]
    fn forward(self) -> Self::Direction {
        self
    }

    #[inline]
    fn backward(self) -> Self::Direction {
        let i = self.to_index();
        unsafe { Self::from_index_unchecked(if i < 4 { i + 4 } else { i - 4 }) }
    }

    #[inline]
    fn from_direction(dir: Self::Direction) -> Self {
        dir
    }
}

/// Shape for lattice graph with Square and Diagonal Edge.
#[derive(Debug, Clone, Copy)]
pub struct SquareDiagonalShape<E = Undirected> {
    h: usize,
    v: usize,
    e: PhantomData<E>,
}

impl<E> SquareDiagonalShape<E> {
    /// Create a new graph.
    #[inline]
    pub fn new(h: usize, v: usize) -> Self {
        Self {
            h,
            v,
            e: PhantomData,
        }
    }
}

// SAFETY: upholds the rules in `Shape`'s safety section. They are checked by `tests/shape_invariants.rs`.
unsafe impl Shape for SquareDiagonalShape {
    type Axis = SquareDiagonalAxis;
    type Coordinate = SquareOffset;
    type OffsetConvertError = ();
    type CoordinateMoveError = ();

    #[inline]
    fn horizontal(&self) -> usize {
        self.h
    }

    #[inline]
    fn vertical(&self) -> usize {
        self.v
    }

    #[inline]
    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError> {
        if coord.0.horizontal < self.horizontal() && coord.0.vertical < self.vertical() {
            Ok(coord.0)
        } else {
            Err(())
        }
    }

    #[inline]
    unsafe fn to_offset_unchecked(&self, coord: Self::Coordinate) -> Offset {
        coord.0
    }

    #[inline]
    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        SquareOffset(offset)
    }

    #[inline]
    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: DirectedSquareDiagonalAxis,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError> {
        let offset = coord.0;
        match dir {
            DirectedSquareDiagonalAxis::N => offset.add_y(1).check_y(self.vertical()),
            DirectedSquareDiagonalAxis::NE => offset
                .add_x(1)
                .check_x(self.horizontal())
                .and_then(|o| o.add_y(1).check_y(self.vertical())),
            DirectedSquareDiagonalAxis::E => offset.add_x(1).check_x(self.horizontal()),
            DirectedSquareDiagonalAxis::SE => offset
                .add_x(1)
                .check_x(self.horizontal())
                .and_then(|o| o.sub_y(1)),

            DirectedSquareDiagonalAxis::S => offset.sub_y(1),
            DirectedSquareDiagonalAxis::SW => offset.sub_x(1).and_then(|o| o.sub_y(1)),
            DirectedSquareDiagonalAxis::W => offset.sub_x(1),
            DirectedSquareDiagonalAxis::NW => offset
                .sub_x(1)
                .and_then(|o| o.add_y(1).check_y(self.vertical())),
        }
        .map(SquareOffset)
        .ok_or(())
    }
}

// SAFETY: upholds the rules in `Shape`'s safety section. They are checked by `tests/shape_invariants.rs`.
unsafe impl Shape for SquareDiagonalShape<Directed> {
    type Axis = DirectedSquareDiagonalAxis;
    type Coordinate = SquareOffset;
    type OffsetConvertError = ();
    type CoordinateMoveError = ();

    #[inline]
    fn horizontal(&self) -> usize {
        self.h
    }

    #[inline]
    fn vertical(&self) -> usize {
        self.v
    }

    #[inline]
    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError> {
        if coord.0.horizontal < self.horizontal() && coord.0.vertical < self.vertical() {
            Ok(coord.0)
        } else {
            Err(())
        }
    }

    #[inline]
    unsafe fn to_offset_unchecked(&self, coord: Self::Coordinate) -> Offset {
        coord.0
    }

    #[inline]
    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        SquareOffset(offset)
    }

    #[inline]
    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: DirectedSquareDiagonalAxis,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError> {
        let offset = coord.0;
        match dir {
            DirectedSquareDiagonalAxis::N => offset.add_y(1).check_y(self.vertical()),
            DirectedSquareDiagonalAxis::NE => offset
                .add_x(1)
                .check_x(self.horizontal())
                .and_then(|o| o.add_y(1).check_y(self.vertical())),
            DirectedSquareDiagonalAxis::E => offset.add_x(1).check_x(self.horizontal()),
            DirectedSquareDiagonalAxis::SE => offset
                .add_x(1)
                .check_x(self.horizontal())
                .and_then(|o| o.sub_y(1)),

            DirectedSquareDiagonalAxis::S => offset.sub_y(1),
            DirectedSquareDiagonalAxis::SW => offset.sub_x(1).and_then(|o| o.sub_y(1)),
            DirectedSquareDiagonalAxis::W => offset.sub_x(1),
            DirectedSquareDiagonalAxis::NW => offset
                .sub_x(1)
                .and_then(|o| o.add_y(1).check_y(self.vertical())),
        }
        .map(SquareOffset)
        .ok_or(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use petgraph::visit::*;

    type SquareGraph<N, E> = super::UndirectedSquareGraph<N, E>;

    #[test]
    fn gen_test() {
        let sq = SquareGraph::new_with(
            SquareShape::new(4, 3),
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             })| x + 2 * y,
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             }),
             _d| (x + 2 * y) as i32,
        );
        assert_eq!(sq.s.horizontal(), 4);
        assert_eq!(sq.s.vertical(), 3);
        assert_eq!(sq.node_weight((0, 0).into()), Some(&0));
        assert_eq!(sq.node_weight((0, 1).into()), Some(&2));
        assert_eq!(sq.node_weight((1, 0).into()), Some(&1));
        assert_eq!(sq.node_weight((2, 0).into()), Some(&2));
        assert_eq!(sq.node_weight((3, 0).into()), Some(&3));
        assert_eq!(sq.node_weight((4, 0).into()), None);
        assert_eq!(sq.node_weight((0, 2).into()), Some(&4));
        assert_eq!(sq.node_weight((0, 3).into()), None);
        assert_eq!(
            sq.edge_weight(((0, 0).into(), SquareAxis::X).into()),
            Some(&0)
        );
        assert_eq!(
            sq.edge_weight(((0, 2).into(), SquareAxis::X).into()),
            Some(&4)
        );
        assert_eq!(sq.edge_weight(((0, 2).into(), SquareAxis::Y)), None);
        assert_eq!(sq.edge_weight(((3, 0).into(), SquareAxis::X)), None);
        assert_eq!(sq.edge_weight(((3, 0).into(), SquareAxis::Y)), Some(&3));
    }

    #[test]
    fn node_identifiers() {
        let sq = SquareGraph::new_with(
            SquareShape::new(4, 3),
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             })| x + 2 * y,
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             }),
             _d| Some((x + 2 * y) as i32),
        );
        let mut count = 0;
        for (i, x) in sq.node_identifiers().enumerate() {
            let x2 = sq.to_index(x);
            assert_eq!(x2, i);
            let x3 = sq.from_index(x2);
            assert_eq!(x, x3);
            count += 1;
        }
        assert_eq!(count, 12);
    }

    #[test]
    fn neighbors() {
        let sq = SquareGraph::new_with(
            SquareShape::new(3, 5),
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             })| x + 2 * y,
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             }),
             _d| Some((x + 2 * y) as i32),
        );

        let v00 = sq.neighbors((0, 0).into());
        debug_assert!(v00.eq([(1, 0), (0, 1)]));

        let v04 = sq.neighbors((0, 4).into());
        debug_assert!(v04.eq([(1, 4), (0, 3)]));

        let v20 = sq.neighbors((2, 0).into());
        debug_assert!(v20.eq([(2, 1), (1, 0)]));

        let v24 = sq.neighbors((2, 4).into());
        debug_assert!(v24.eq([(1, 4), (2, 3)]));

        let v12 = sq.neighbors((1, 2).into());
        debug_assert!(v12.eq([(2, 2), (1, 3), (0, 2), (1, 1)]));
    }

    #[test]
    fn edges() {
        let sq = SquareGraph::new_with(
            SquareShape::new(3, 5),
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             })| x + 2 * y,
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             }),
             _d| (x + 2 * y) as i32,
        );

        debug_assert!(sq
            .edges((0, 0).into())
            .map(|e| e.target())
            .eq([(1, 0), (0, 1)]));

        debug_assert!(sq.edges((0, 0).into()).map(|e| e.edge_weight).eq(&[0, 0]));
        debug_assert!(sq
            .edges((1, 1).into())
            .map(|e| e.edge_weight)
            .eq(&[3, 3, 2, 1]));

        debug_assert!(sq.edges((1, 2).into()).map(|e| e.target()).eq([
            (2, 2),
            (1, 3),
            (0, 2),
            (1, 1)
        ]));
    }

    #[test]
    fn astar() {
        let sq = SquareGraph::new_with(
            SquareShape::new(4, 3),
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             })| x + 2 * y,
            |SquareOffset(Offset {
                 horizontal: x,
                 vertical: y,
             }),
             d| { (x + 2 * y) as i32 * if d == SquareAxis::X { 1 } else { 3 } },
        );

        let x = petgraph::algo::astar(
            &sq,
            (0, 0).into(),
            |x| x == (2, 1),
            |e| *e.weight(),
            |x| (x.0.horizontal as i32 - 2).abs() + (x.0.vertical as i32 - 1).abs(),
        );
        assert!(x.is_some());
        let (d, p) = x.unwrap();
        assert_eq!(d, 5);
        assert_eq!(p, [(0, 0), (0, 1), (1, 1), (2, 1)]);

        let x = petgraph::algo::astar(
            &sq,
            (2, 1).into(),
            |x| x == (0, 0),
            |e| *e.weight(),
            |x| (x.0.horizontal as i32).abs() + (x.0.vertical as i32).abs(),
        );
        assert!(x.is_some());
        let (d, p) = x.unwrap();
        assert_eq!(d, 5);
        assert_eq!(p, [(2, 1), (1, 1), (0, 1), (0, 0)])
    }
}
