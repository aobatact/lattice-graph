//! Checker for the rules in the safety section of [`Shape`].

use super::{Axis, AxisDirection, Offset, Shape};
use core::fmt;

/// A rule of [`Shape`] (see its safety section) that [`check_shape`] found broken.
///
/// `offset` is the source node and `direction` is the index of the direction
/// ([`AxisDirection::dir_to_index`]) where the rule broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShapeCheckError {
    /// [`Axis::from_index`] returned `None` for an index in `0..COUNT`,
    /// or [`Axis::to_index`] didn't return the index back.
    AxisIndex {
        /// Index of the axis.
        index: usize,
    },
    /// [`Axis::from_index`] returned `Some` for `COUNT`.
    AxisIndexOutOfRange,
    /// `forward`, `backward`, [`Axis::from_direction`] or [`Axis::is_forward_direction`]
    /// of the axis don't agree with each other or with the direction indices.
    AxisDirection {
        /// Index of the axis.
        index: usize,
    },
    /// [`AxisDirection::dir_from_index`] returned `None` for an index in `0..UNDIRECTED_COUNT`,
    /// [`AxisDirection::dir_to_index`] didn't return the index back,
    /// or [`Axis::from_direction`] returned an axis out of range.
    DirectionIndex {
        /// Index of the direction.
        index: usize,
    },
    /// [`AxisDirection::dir_from_index`] returned `Some` for `UNDIRECTED_COUNT`.
    DirectionIndexOutOfRange,
    /// [`AxisDirection::init`] or [`AxisDirection::next_direction`] doesn't iterate
    /// the directions in the index order.
    DirectionOrder {
        /// Index of the direction.
        index: usize,
    },
    /// `horizontal() * vertical()` overflows.
    SizeOverflow,
    /// `horizontal()` or `vertical()` returned a different value for a clone or for another call.
    SizeChanged,
    /// [`Shape::to_offset`] (or [`Shape::to_offset_unchecked`]) didn't return the offset back
    /// for a coordinate from [`Shape::offset_to_coordinate`].
    OffsetRoundTrip {
        /// The offset.
        offset: Offset,
    },
    /// [`Shape::move_coord`] returned a coordinate outside of the shape,
    /// or [`Shape::move_offset`] returned an offset outside of the shape.
    MoveOutOfRange {
        /// Source offset.
        offset: Offset,
        /// Index of the direction.
        direction: usize,
    },
    /// [`Shape::move_offset`] (or [`Shape::move_coord_unchecked`]) didn't agree with [`Shape::move_coord`],
    /// or returned a different result for the same input.
    MoveMismatch {
        /// Source offset.
        offset: Offset,
        /// Index of the direction.
        direction: usize,
    },
    /// Moving back in the reversed direction ([`Axis::reverse_direction`]) didn't return to the source.
    MoveNotSymmetric {
        /// Source offset.
        offset: Offset,
        /// Index of the direction.
        direction: usize,
    },
}

impl fmt::Display for ShapeCheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use ShapeCheckError::*;
        match self {
            AxisIndex { index } => write!(f, "axis index {} doesn't round-trip", index),
            AxisIndexOutOfRange => write!(f, "`Axis::from_index(COUNT)` returned `Some`"),
            AxisDirection { index } => write!(
                f,
                "forward/backward directions of axis {} are inconsistent",
                index
            ),
            DirectionIndex { index } => {
                write!(f, "direction index {} doesn't round-trip", index)
            }
            DirectionIndexOutOfRange => write!(
                f,
                "`AxisDirection::dir_from_index(UNDIRECTED_COUNT)` returned `Some`"
            ),
            DirectionOrder { index } => write!(
                f,
                "directions aren't iterated in index order at direction {}",
                index
            ),
            SizeOverflow => write!(f, "`horizontal() * vertical()` overflows"),
            SizeChanged => write!(f, "`horizontal()` or `vertical()` isn't stable"),
            OffsetRoundTrip { offset } => {
                write!(f, "offset {:?} doesn't round-trip through the coordinate", offset)
            }
            MoveOutOfRange { offset, direction } => write!(
                f,
                "moving from {:?} in direction {} goes outside of the shape",
                offset, direction
            ),
            MoveMismatch { offset, direction } => write!(
                f,
                "`move_offset` and `move_coord` disagree from {:?} in direction {}",
                offset, direction
            ),
            MoveNotSymmetric { offset, direction } => write!(
                f,
                "moving from {:?} in direction {} and back doesn't return to the source",
                offset, direction
            ),
        }
    }
}

impl std::error::Error for ShapeCheckError {}

/// Checks that `s` follows the rules in the safety section of [`Shape`].
///
/// Use it in the tests of your own `unsafe impl Shape`.
/// It only calls the methods of [`Shape`], [`Axis`] and [`AxisDirection`],
/// and never builds a [`LatticeGraph`](`crate::lattice_abstract::LatticeGraph`),
/// so it is safe to run on a broken implementation.
///
/// It is not a proof of safety. It checks only this one value of the shape (e.g. its size),
/// so check several sizes, including the small and the odd ones.
/// It takes time proportional to the node count times the direction count.
///
/// # Panics
///
/// Panics if [`Shape::validate`] panics (it is called first, as when building a graph),
/// or if a method of the shape panics.
///
/// # Example
///
/// ```
/// use lattice_graph::lattice_abstract::shapes::check_shape;
/// use lattice_graph::lattice_abstract::square::SquareShape;
///
/// for (h, v) in [(1, 1), (2, 3), (5, 4)] {
///     check_shape(&SquareShape::<petgraph::Undirected>::new(h, v)).unwrap();
/// }
/// ```
pub fn check_shape<S: Shape>(s: &S) -> Result<(), ShapeCheckError> {
    s.validate();
    check_axis::<S>()?;
    check_size(s)?;

    let h = s.horizontal();
    let v = s.vertical();
    for oh in 0..h {
        for ov in 0..v {
            let offset = Offset::new(oh, ov);
            check_offset(s, offset)?;
            for direction in 0..S::Axis::UNDIRECTED_COUNT {
                check_move(s, offset, direction)?;
            }
        }
    }
    Ok(())
}

fn check_axis<S: Shape>() -> Result<(), ShapeCheckError> {
    use ShapeCheckError::*;
    type D<S> = <<S as Shape>::Axis as Axis>::Direction;
    let count = S::Axis::COUNT;
    let dcount = S::Axis::UNDIRECTED_COUNT;
    if dcount != if S::Axis::DIRECTED { count } else { count * 2 } {
        return Err(DirectionIndexOutOfRange);
    }

    for index in 0..count {
        let a = S::Axis::from_index(index).ok_or(AxisIndex { index })?;
        if a.to_index() != index {
            return Err(AxisIndex { index });
        }
        let forward = a.forward();
        let ok = forward.dir_to_index() == index
            && S::Axis::is_forward_direction(&forward)
            && S::Axis::from_direction(forward) == a;
        // Directed axis: `backward` is another axis, and every direction is forward.
        let ok = ok
            && if S::Axis::DIRECTED {
                S::Axis::is_forward_direction(&a.backward()) && a.backward().dir_to_index() < count
            } else {
                let backward = a.backward();
                backward.dir_to_index() == index + count
                    && !S::Axis::is_forward_direction(&backward)
                    && S::Axis::from_direction(backward) == a
            };
        if !ok {
            return Err(AxisDirection { index });
        }
    }
    if S::Axis::from_index(count).is_some() {
        return Err(AxisIndexOutOfRange);
    }

    for index in 0..dcount {
        let d = D::<S>::dir_from_index(index).ok_or(DirectionIndex { index })?;
        if d.dir_to_index() != index || S::Axis::from_direction(d.clone()).to_index() >= count {
            return Err(DirectionIndex { index });
        }
        let next = d.next_direction().map(|n| n.dir_to_index());
        let expected = if index + 1 < dcount { Some(index + 1) } else { None };
        if next != expected {
            return Err(DirectionOrder { index });
        }
    }
    if D::<S>::dir_from_index(dcount).is_some() {
        return Err(DirectionIndexOutOfRange);
    }
    if dcount > 0 && D::<S>::init().dir_to_index() != 0 {
        return Err(DirectionOrder { index: 0 });
    }
    Ok(())
}

fn check_size<S: Shape>(s: &S) -> Result<(), ShapeCheckError> {
    let (h, v) = (s.horizontal(), s.vertical());
    if h.checked_mul(v).is_none() {
        return Err(ShapeCheckError::SizeOverflow);
    }
    let c = s.clone();
    let same = |x: &S| x.horizontal() == h && x.vertical() == v;
    if !same(s) || !same(&c) || c.node_count() != h * v || s.node_count() != h * v {
        return Err(ShapeCheckError::SizeChanged);
    }
    Ok(())
}

fn in_range<S: Shape>(s: &S, o: Offset) -> bool {
    o.horizontal() < s.horizontal() && o.vertical() < s.vertical()
}

fn check_offset<S: Shape>(s: &S, offset: Offset) -> Result<(), ShapeCheckError> {
    let c = s.offset_to_coordinate(offset);
    if s.to_offset(c).ok() != Some(offset) {
        return Err(ShapeCheckError::OffsetRoundTrip { offset });
    }
    // SAFETY: `c` is valid, as `to_offset` succeeded and `offset` is inside the shape.
    if unsafe { s.to_offset_unchecked(c) } != offset {
        return Err(ShapeCheckError::OffsetRoundTrip { offset });
    }
    Ok(())
}

fn check_move<S: Shape>(s: &S, offset: Offset, direction: usize) -> Result<(), ShapeCheckError> {
    use ShapeCheckError::*;
    // `check_axis` succeeded, so every index in `0..UNDIRECTED_COUNT` is valid.
    let d = <<S::Axis as Axis>::Direction as super::AxisDirection>::dir_from_index(direction)
        .ok_or(DirectionIndex { index: direction })?;
    let c = s.offset_to_coordinate(offset);

    // Check `move_coord` first: the default `move_offset` panics when `move_coord` goes outside.
    let by_coord = match s.move_coord(c, d.clone()) {
        Ok(t) => match s.to_offset(t) {
            Ok(o) if in_range(s, o) => {
                // SAFETY: both the source and the target are valid.
                if unsafe { s.move_coord_unchecked(c, d.clone()) } != t {
                    return Err(MoveMismatch { offset, direction });
                }
                Some(o)
            }
            _ => return Err(MoveOutOfRange { offset, direction }),
        },
        Err(_) => None,
    };
    let by_offset = s.move_offset(offset, &d).ok();
    if let Some(o) = by_offset {
        if !in_range(s, o) {
            return Err(MoveOutOfRange { offset, direction });
        }
    }
    if by_offset != by_coord || s.move_offset(offset, &d).ok() != by_offset {
        return Err(MoveMismatch { offset, direction });
    }

    if let Some(target) = by_offset {
        let back = s.move_offset(target, &S::Axis::reverse_direction(&d)).ok();
        if back != Some(offset) {
            return Err(MoveNotSymmetric { offset, direction });
        }
    }
    Ok(())
}
