//! `check_shape` must detect broken `Shape` implementations.
//!
//! The shapes here break the rules on purpose. They are only passed to `check_shape`
//! and never used to build a `LatticeGraph`.

use lattice_graph::lattice_abstract::shapes::{check_shape, Offset, Shape, ShapeCheckError};
use lattice_graph::lattice_abstract::square::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bug {
    None,
    MoveOutOfRange,
    Asymmetric,
    MoveOffsetMismatch,
    UnstableSize,
}

#[derive(Clone, Debug)]
struct Broken {
    inner: SquareShape,
    bug: Bug,
    calls: Cell<usize>,
}

impl Broken {
    fn new(bug: Bug) -> Self {
        Self { inner: SquareShape::new(3, 3), bug, calls: Cell::new(0) }
    }
}

// SAFETY: it is NOT safe. Only used with `check_shape`.
unsafe impl Shape for Broken {
    type Axis = SquareAxis;
    type Coordinate = SquareOffset;
    type OffsetConvertError = ();
    type CoordinateMoveError = ();

    fn horizontal(&self) -> usize {
        if self.bug == Bug::UnstableSize {
            self.calls.set(self.calls.get() + 1);
            return 3 + self.calls.get() % 2;
        }
        self.inner.horizontal()
    }
    fn vertical(&self) -> usize {
        self.inner.vertical()
    }
    fn to_offset(&self, coord: SquareOffset) -> Result<Offset, ()> {
        self.inner.to_offset(coord)
    }
    fn offset_to_coordinate(&self, offset: Offset) -> SquareOffset {
        self.inner.offset_to_coordinate(offset)
    }
    fn move_coord(&self, coord: SquareOffset, dir: DirectedSquareAxis) -> Result<SquareOffset, ()> {
        let o = coord.0;
        match (self.bug, dir) {
            // Moving out of the right edge gives a coordinate outside of the shape.
            (Bug::MoveOutOfRange, DirectedSquareAxis::X) if o.horizontal() == 2 => {
                return Ok((3, o.vertical()).into())
            }
            // (0, 0) -> X goes to (1, 1), but (1, 1) -> RX goes to (0, 1).
            (Bug::Asymmetric, DirectedSquareAxis::X) if o == Offset::new(0, 0) => {
                return Ok((1, 1).into())
            }
            _ => {}
        }
        self.inner.move_coord(coord, dir)
    }
    fn move_offset(&self, offset: Offset, dir: &DirectedSquareAxis) -> Result<Offset, ()> {
        if self.bug == Bug::MoveOffsetMismatch {
            return Err(());
        }
        let c = self.move_coord(self.offset_to_coordinate(offset), *dir)?;
        self.to_offset(c)
    }
}

#[test]
fn accepts_valid_shape() {
    assert_eq!(check_shape(&Broken::new(Bug::None)), Ok(()));
}

#[test]
fn detects_move_out_of_range() {
    assert!(matches!(
        check_shape(&Broken::new(Bug::MoveOutOfRange)),
        Err(ShapeCheckError::MoveOutOfRange { direction: 0, .. })
    ));
}

#[test]
fn detects_asymmetric_move() {
    assert_eq!(
        check_shape(&Broken::new(Bug::Asymmetric)),
        Err(ShapeCheckError::MoveNotSymmetric { offset: Offset::new(0, 0), direction: 0 })
    );
}

#[test]
fn detects_move_offset_mismatch() {
    assert!(matches!(
        check_shape(&Broken::new(Bug::MoveOffsetMismatch)),
        Err(ShapeCheckError::MoveMismatch { .. })
    ));
}

#[test]
fn detects_unstable_size() {
    assert_eq!(check_shape(&Broken::new(Bug::UnstableSize)), Err(ShapeCheckError::SizeChanged));
}

#[test]
fn error_message() {
    let e = check_shape(&Broken::new(Bug::Asymmetric)).unwrap_err();
    assert!(e.to_string().contains("doesn't return to the source"), "{}", e);
    let _: &dyn std::error::Error = &e;
}
