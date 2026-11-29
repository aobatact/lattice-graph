//! Shapes to define the behavior of the [`LatticeGraph`](`crate::lattice_abstract::LatticeGraph`)
//!
//! If you want to create your own lattice based graph, use this to implement your own lattice.
//!

use crate::unreachable_debug_checked;

mod check;
pub use check::{check_shape, ShapeCheckError};

/// Shape of the 2d lattice.
/// It decides the behavior of the coordinate.
///
/// # Safety
///
/// [`LatticeGraph`](`crate::lattice_abstract::LatticeGraph`) indexes its storage without bounds checks
/// and reads edge weights that it assumes are initialized, based on what this trait returns.
/// An implementation must guarantee all of the following. Breaking any of them is undefined behavior.
///
/// * **Size:** [`horizontal`](`Shape::horizontal`) and [`vertical`](`Shape::vertical`) always return
///   the same values for a value of the shape and for its clones, and their product doesn't overflow.
/// * **Offset range:** [`to_offset`](`Shape::to_offset`) and [`move_offset`](`Shape::move_offset`)
///   return `Ok` only with an offset inside `horizontal() x vertical()`.
///   For a valid input, [`to_offset_unchecked`](`Shape::to_offset_unchecked`) returns the same offset as `to_offset`.
/// * **Moves:** [`move_offset`](`Shape::move_offset`) gives the same result as converting the offset
///   with [`offset_to_coordinate`](`Shape::offset_to_coordinate`), moving with [`move_coord`](`Shape::move_coord`)
///   and converting back, and is deterministic.
/// * **Symmetry:** if `move_offset(a, d)` is `Ok(b)`, then `move_offset(b, Axis::reverse_direction(&d))` is `Ok(a)`.
///   (The edge between them is stored only once, at the node from which the direction is forward.)
/// * **Axis:** for [`Self::Axis`](`Shape::Axis`),
///   [`from_index`](`Axis::from_index`) returns `Some` exactly for `0..COUNT` and
///   [`to_index`](`Axis::to_index`) is its inverse;
///   for its [`Direction`](`Axis::Direction`), [`dir_from_index`](`AxisDirection::dir_from_index`)
///   returns `Some` exactly for `0..UNDIRECTED_COUNT` and [`dir_to_index`](`AxisDirection::dir_to_index`) is its inverse.
///   When the axis is not [`DIRECTED`](`Axis::DIRECTED`), `axis.forward()` has the index `axis.to_index()`
///   and `axis.backward()` has the index `axis.to_index() + COUNT`.
///   [`from_direction`](`Axis::from_direction`) and [`is_forward_direction`](`Axis::is_forward_direction`)
///   agree with `forward` and `backward`.
/// * **Unchecked methods:** overridden `*_unchecked` methods behave as the checked ones
///   whenever their safety preconditions hold.
///
/// For a correct (not only memory safe) graph, [`offset_to_coordinate`](`Shape::offset_to_coordinate`)
/// should also be the inverse of [`to_offset`](`Shape::to_offset`).
///
/// [`validate`](`Shape::validate`) is called once when a graph is created. Use it to reject
/// parameters (such as the size) for which these rules can't hold.
///
/// Use [`check_shape`] in the tests of your implementation to check these rules for some sizes.
pub unsafe trait Shape: Clone {
    /// Axis of the lattice.
    type Axis: Axis;
    /// Coordinate of the lattice graph.
    type Coordinate: Coordinate;
    /// Error to return when [`to_offset`](`Shape::to_offset`) fails.
    /// Should set [`Infallible`](`core::convert::Infallible`) when the graph is looped and never to fail.
    type OffsetConvertError: core::fmt::Debug + Clone;
    /// Error to return when [`move_coord`](`Shape::move_coord`) fails.
    /// Should set [`Infallible`](`core::convert::Infallible`) when the graph is looped and never to fail.
    type CoordinateMoveError: core::fmt::Debug + Clone;

    /// Horizontal node count.
    fn horizontal(&self) -> usize;
    /// Vertical node count.
    fn vertical(&self) -> usize;
    /// Node count.
    #[inline]
    fn node_count(&self) -> usize {
        self.horizontal() * self.vertical()
    }
    /// Check the parameters of the shape, such as its size.
    /// [`LatticeGraph`](`crate::lattice_abstract::LatticeGraph`) calls this once when it is created,
    /// so a shape that can't satisfy the rules in [Safety](`Shape#safety`) should panic here.
    /// The default implementation does nothing.
    ///
    /// # Panics
    ///
    /// Panics if the shape can't build a consistent lattice.
    #[inline]
    fn validate(&self) {}
    /// Convert coordinate to `Offset`.
    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError>;
    /// Convert coordinate to Offset without a check.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the coordinate is valid for this shape.
    /// Invalid coordinates may cause undefined behavior.
    #[inline]
    unsafe fn to_offset_unchecked(&self, coord: Self::Coordinate) -> Offset {
        self.to_offset(coord)
            .unwrap_or_else(|_| crate::unreachable_debug_checked())
    }
    /// Convert coordinate from `Offset`.
    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate;

    /// Convert coordinate from index.
    #[inline]
    fn index_to_coordinate(&self, index: usize) -> Self::Coordinate {
        self.offset_to_coordinate(self.index_to_offset(index))
    }
    /// Covert coordinate to index.
    fn to_index(&self, coord: Self::Coordinate) -> Option<usize> {
        let offset = self.to_offset(coord);
        offset.ok().map(|o| self.offset_to_index(o))
    }
    /// Convert index to offset.
    #[inline]
    fn index_to_offset(&self, index: usize) -> Offset {
        let v = index % self.vertical();
        let h = index / self.vertical();
        Offset::new(h, v)
    }
    /// Covert offset to index.
    #[inline]
    fn offset_to_index(&self, o: Offset) -> usize {
        o.horizontal * self.vertical() + o.vertical
    }

    /// Edge count of horizontal. May differ by the axis info.
    #[deprecated]
    fn horizontal_edge_size(&self, _axis: Self::Axis) -> usize {
        self.horizontal()
    }
    /// Edge count of vertical. May differ by the axis info.
    #[deprecated]
    fn vertical_edge_size(&self, _axis: Self::Axis) -> usize {
        self.vertical()
    }
    /// Move coordinates to the next coordinate in the direction.
    /// Coordinate should be a valid coordinate and should be checked before using `move_coord`.
    /// This is because the target coordinate might be valid even thought the source coord is invalid,
    /// and some code validate the direction by moving the coord.
    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError>;

    /// Move offset directly to the next offset in the direction.
    /// This is more efficient than converting offset->coord->move->coord->offset.
    #[inline]
    fn move_offset(
        &self,
        offset: Offset,
        dir: &<Self::Axis as Axis>::Direction,
    ) -> Result<Offset, Self::CoordinateMoveError> {
        let coord = self.offset_to_coordinate(offset);
        let moved = self.move_coord(coord, dir.clone())?;
        // `move_coord` succeeded, so `moved` must be inside the shape.
        // An inconsistent `Shape` implementation panics here instead of causing UB.
        Ok(self
            .to_offset(moved)
            .expect("`move_coord` returned a coordinate outside of the shape"))
    }
    /// Move coordinates to the next coordinate in the direction.
    /// Caller should be sure that the source and the target coord is valid coord.
    ///
    /// # Safety
    ///
    /// The caller must ensure that both the source coordinate is valid and that
    /// moving in the given direction results in a valid coordinate within the shape bounds.
    unsafe fn move_coord_unchecked(
        &self,
        coord: Self::Coordinate,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Self::Coordinate {
        self.move_coord(coord, dir)
            .unwrap_or_else(|_| unreachable_debug_checked())
    }
    ///Check whether two coordinates is in neighbor.
    #[inline]
    fn is_neighbor(&self, a: Self::Coordinate, b: Self::Coordinate) -> bool {
        self.get_direction(a, b).is_some()
    }
    ///Get direction if two coordinates is in neighbor.
    fn get_direction(
        &self,
        source: Self::Coordinate,
        target: Self::Coordinate,
    ) -> Option<<Self::Axis as Axis>::Direction> {
        let a = source;
        let b = target;
        // `move_coord` only validates the target, so the source must be checked here.
        self.to_offset(a).ok()?;
        for i in 0..<Self::Axis as Axis>::UNDIRECTED_COUNT {
            let d = unsafe { <Self::Axis as Axis>::Direction::dir_from_index_unchecked(i) };
            let c = self.move_coord(a, d.clone());
            if let Ok(c) = c {
                if c == b {
                    return Some(d);
                }
            }
        }
        None
    }
}

// SAFETY: every method forwards to `S`, which upholds the rules.
unsafe impl<S: Shape> Shape for &S {
    type Axis = S::Axis;
    type Coordinate = S::Coordinate;
    type OffsetConvertError = S::OffsetConvertError;
    type CoordinateMoveError = S::CoordinateMoveError;

    fn to_offset(&self, coord: Self::Coordinate) -> Result<Offset, Self::OffsetConvertError> {
        (*self).to_offset(coord)
    }

    unsafe fn to_offset_unchecked(&self, coord: Self::Coordinate) -> Offset {
        (*self).to_offset_unchecked(coord)
    }

    fn offset_to_coordinate(&self, offset: Offset) -> Self::Coordinate {
        (*self).offset_to_coordinate(offset)
    }

    fn horizontal(&self) -> usize {
        (*self).horizontal()
    }

    fn vertical(&self) -> usize {
        (*self).vertical()
    }

    fn validate(&self) {
        (*self).validate()
    }

    fn move_coord(
        &self,
        coord: Self::Coordinate,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Result<Self::Coordinate, Self::CoordinateMoveError> {
        (*self).move_coord(coord, dir)
    }

    fn move_offset(
        &self,
        offset: Offset,
        dir: &<Self::Axis as Axis>::Direction,
    ) -> Result<Offset, Self::CoordinateMoveError> {
        (*self).move_offset(offset, dir)
    }

    unsafe fn move_coord_unchecked(
        &self,
        coord: Self::Coordinate,
        dir: <Self::Axis as Axis>::Direction,
    ) -> Self::Coordinate {
        (*self).move_coord_unchecked(coord, dir)
    }

    fn node_count(&self) -> usize {
        (*self).node_count()
    }

    fn index_to_coordinate(&self, index: usize) -> Self::Coordinate {
        (*self).index_to_coordinate(index)
    }

    fn to_index(&self, coord: Self::Coordinate) -> Option<usize> {
        (*self).to_index(coord)
    }

    fn index_to_offset(&self, index: usize) -> Offset {
        (*self).index_to_offset(index)
    }

    fn offset_to_index(&self, o: Offset) -> usize {
        (*self).offset_to_index(o)
    }

    fn is_neighbor(&self, a: Self::Coordinate, b: Self::Coordinate) -> bool
    where
        Self::Coordinate: PartialEq,
    {
        (*self).is_neighbor(a, b)
    }

    fn get_direction(
        &self,
        source: Self::Coordinate,
        target: Self::Coordinate,
    ) -> Option<<Self::Axis as Axis>::Direction>
    where
        Self::Coordinate: PartialEq,
    {
        (*self).get_direction(source, target)
    }
}

/// Axis of the graph. It holds what direction of edge which node has.
pub trait Axis: Copy + PartialEq {
    /// Number of axis.
    const COUNT: usize;
    /// Whether it is Directed or not.
    const DIRECTED: bool;
    /// Number of direction. If this axis is not directed, it is `COUNT * 2`, otherwise `COUNT`.
    const UNDIRECTED_COUNT: usize = if Self::DIRECTED {
        Self::COUNT
    } else {
        Self::COUNT * 2
    };
    /// For tricks to optimize for undirected graph, and not to regress performance of directed graph.
    /// If the axis is `DIRECTED`, should set `Self`.
    type Direction: AxisDirection;
    /// Convert to index.
    fn to_index(&self) -> usize;
    /// Convert form index.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the index is within valid bounds for this coordinate type.
    #[inline]
    unsafe fn from_index_unchecked(index: usize) -> Self {
        Self::from_index(index).unwrap_or_else(|| unreachable_debug_checked())
    }
    /// Convert form index.
    fn from_index(index: usize) -> Option<Self>
    where
        Self: Sized;
    /// To forward direction. It is nop when Axis is `DIRECTED`.
    fn forward(self) -> Self::Direction;
    /// To backward direction. It reverses when Axis is `DIRECTED`.
    fn backward(self) -> Self::Direction;
    /// Check the direction is forward for this axis.
    /// Returns true if the direction is `DIRECTED` is `true`, or the index of the axis and direction matches.
    #[inline]
    fn is_forward_direction(dir: &Self::Direction) -> bool {
        Self::DIRECTED || dir.dir_to_index() == Self::from_direction(dir.clone()).to_index()
    }
    /// Convert from direction.
    fn from_direction(dir: Self::Direction) -> Self;

    /// Reverse the direction.
    #[inline]
    fn reverse_direction(dir: &Self::Direction) -> Self::Direction {
        let a = Self::from_direction(dir.clone());
        if Self::is_forward_direction(dir) {
            a.backward()
        } else {
            a.forward()
        }
    }

    #[inline]
    fn next_direction(dir: &Self::Direction) -> Option<Self::Direction>
    where
        Self::Direction: Sized,
    {
        let current_index = dir.dir_to_index();
        let next_index = current_index + 1;
        if next_index < Self::UNDIRECTED_COUNT {
            Some(unsafe { Self::Direction::dir_from_index_unchecked(next_index) })
        } else {
            None
        }
    }
}

/// Direction of axis. It tells which direction is connected to node.
pub trait AxisDirection: Clone + std::fmt::Debug {
    /// Convert to index.
    fn dir_to_index(&self) -> usize;
    /// Convert from index.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the index corresponds to a valid direction value.
    unsafe fn dir_from_index_unchecked(index: usize) -> Self;
    /// Convert from index.
    fn dir_from_index(index: usize) -> Option<Self>
    where
        Self: Sized;
    /// Get the initial direction (first direction in iteration order).
    fn init() -> Self
    where
        Self: Sized;
    /// Get the next direction in iteration order.
    /// Returns `None` if this is the last direction.
    fn next_direction(&self) -> Option<Self>
    where
        Self: Sized;
}

/// Implementation for Axis of directed graph.
impl<A> AxisDirection for A
where
    A: Axis<Direction = Self> + std::fmt::Debug,
{
    #[inline]
    fn dir_to_index(&self) -> usize {
        <Self as Axis>::to_index(self)
    }
    #[inline]
    unsafe fn dir_from_index_unchecked(index: usize) -> Self {
        <Self as Axis>::from_index_unchecked(index)
    }
    #[inline]
    fn dir_from_index(index: usize) -> Option<Self>
    where
        Self: Sized,
    {
        <Self as Axis>::from_index(index)
    }
    #[inline]
    fn init() -> Self
    where
        Self: Sized,
    {
        unsafe { Self::dir_from_index_unchecked(0) }
    }
    #[inline]
    fn next_direction(&self) -> Option<Self>
    where
        Self: Sized,
    {
        A::next_direction(self)
    }
}

/// Implementation of [`AxisDirection`] when [`Axis::DIRECTED`] is false.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[deprecated]
pub enum Direction<T> {
    Forward(T),
    Backward(T),
}

#[allow(deprecated)]
impl<T: Axis + std::fmt::Debug> AxisDirection for Direction<T> {
    fn dir_to_index(&self) -> usize {
        match self {
            Direction::Forward(x) => x.to_index(),
            Direction::Backward(x) => x.to_index() + T::COUNT,
        }
    }

    unsafe fn dir_from_index_unchecked(index: usize) -> Self {
        if index < T::COUNT {
            Direction::Forward(T::from_index_unchecked(index))
        } else {
            Direction::Backward(T::from_index_unchecked(index - T::COUNT))
        }
    }

    fn dir_from_index(index: usize) -> Option<Self>
    where
        Self: Sized,
    {
        if index < T::COUNT {
            Some(unsafe { Direction::Forward(T::from_index_unchecked(index)) })
        } else {
            T::from_index(index - T::COUNT).map(|x| Direction::Backward(x))
        }
    }

    fn init() -> Self
    where
        Self: Sized,
    {
        unsafe { Self::dir_from_index_unchecked(0) }
    }

    fn next_direction(&self) -> Option<Self>
    where
        Self: Sized,
    {
        let current_index = self.dir_to_index();
        let next_index = current_index + 1;
        if next_index < T::UNDIRECTED_COUNT {
            Some(unsafe { Self::dir_from_index_unchecked(next_index) })
        } else {
            None
        }
    }
}

/// Representation of where is the node in graph.
pub trait Coordinate: Copy + PartialEq {}

/// Actual position in the storage.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Offset {
    pub(crate) horizontal: usize,
    pub(crate) vertical: usize,
}

impl Offset {
    /// Create a new offset.
    pub fn new(h: usize, v: usize) -> Self {
        Offset {
            horizontal: h,
            vertical: v,
        }
    }
    /// Get a horizontal.
    #[inline(always)]
    pub fn horizontal(&self) -> usize {
        self.horizontal
    }
    /// Get a vertical.
    #[inline(always)]
    pub fn vertical(&self) -> usize {
        self.vertical
    }
    #[inline(always)]
    pub(crate) fn add_x(&self, x: usize) -> Self {
        Offset::new(self.horizontal + x, self.vertical)
    }
    #[inline(always)]
    pub(crate) fn add_y(&self, y: usize) -> Self {
        Offset::new(self.horizontal, self.vertical + y)
    }
    #[inline(always)]
    pub(crate) fn set_x(&self, x: usize) -> Self {
        Offset::new(x, self.vertical)
    }
    // pub(crate) fn set_y(&self, y: usize) -> Self {
    //     Offset::new(self.horizontal, y)
    // }
    #[inline(always)]
    pub(crate) fn sub_x(&self, x: usize) -> Option<Self> {
        Some(Offset::new(self.horizontal.checked_sub(x)?, self.vertical))
    }
    #[inline(always)]
    pub(crate) fn sub_y(&self, y: usize) -> Option<Self> {
        Some(Offset::new(self.horizontal, self.vertical.checked_sub(y)?))
    }
    // pub(crate) unsafe fn sub_x_unchecked(&self, x: usize) -> Self {
    //     Offset::new(self.horizontal - x, self.vertical)
    // }
    // pub(crate) unsafe fn sub_y_unchecked(&self, y: usize) -> Self {
    //     Offset::new(self.horizontal, self.vertical - y)
    // }
    #[inline]
    pub(crate) fn check_x(&self, x_max: usize) -> Option<Self> {
        if self.horizontal < x_max {
            Some(*self)
        } else {
            None
        }
    }
    #[inline]
    pub(crate) fn check_y(&self, y_max: usize) -> Option<Self> {
        if self.vertical < y_max {
            Some(*self)
        } else {
            None
        }
    }
}

impl<T: Into<usize>> From<(T, T)> for Offset {
    fn from(offset: (T, T)) -> Self {
        Offset {
            horizontal: offset.0.into(),
            vertical: offset.1.into(),
        }
    }
}

impl<T: From<usize>> From<Offset> for (T, T) {
    fn from(x: Offset) -> Self {
        (x.horizontal.into(), x.vertical.into())
    }
}
