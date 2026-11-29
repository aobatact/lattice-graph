//! Regression tests for out-of-graph coordinates and shape consistency.

use lattice_graph::hex::axial_based;
use lattice_graph::hex::offset_based;
use lattice_graph::hex::shapes::*;
use lattice_graph::square::*;
use petgraph::data::DataMap;
use petgraph::visit::*;

#[test]
fn edges_of_out_of_graph_node_is_empty() {
    let g = UndirectedSquareGraph::<u8, u8>::new(SquareShape::new(3, 3));
    assert_eq!(g.edges((5, 5).into()).count(), 0);
    assert_eq!(g.edges_directed((5, 5).into(), petgraph::Incoming).count(), 0);
    let g = DirectedSquareGraph::<u8, u8>::new(SquareShape::new(3, 3));
    assert_eq!(g.edges((5, 5).into()).count(), 0);
}

#[test]
fn neighbors_of_out_of_graph_node_is_empty() {
    let g = UndirectedSquareGraph::<(), ()>::new(SquareShape::new(3, 3));
    // (3, 0) is just outside, and (2, 0) is inside.
    assert_eq!(g.neighbors((3, 0).into()).count(), 0);
    assert_eq!(g.edges((3, 0).into()).count(), 0);
    let g = axial_based::HexGraph::<(), (), OddR>::new(axial_based::HexAxialShape::new(3, 3));
    assert_eq!(g.neighbors(axial_based::HexAxial::new(-5, 1)).count(), 0);
}

#[test]
fn is_adjacent_requires_both_nodes_in_graph() {
    let g = UndirectedSquareGraph::<(), ()>::new(SquareShape::new(3, 3));
    assert!(!g.is_adjacent(&(), (10, 10).into(), (10, 11).into()));
    assert!(!g.is_adjacent(&(), (2, 0).into(), (3, 0).into()));
    assert!(!g.is_adjacent(&(), (3, 0).into(), (2, 0).into()));
    assert!(g.is_adjacent(&(), (1, 0).into(), (2, 0).into()));

    let g = DirectedSquareGraph::<(), ()>::new(SquareShape::new(3, 3));
    assert!(!g.is_adjacent(&(), (10, 10).into(), (10, 11).into()));
    assert!(g.is_adjacent(&(), (1, 0).into(), (2, 0).into()));
}

#[test]
fn neighbors_directed_matches_edges_directed() {
    let g = DirectedSquareGraph::<(), ()>::new(SquareShape::new(3, 4));
    for n in g.node_identifiers() {
        for d in [petgraph::Outgoing, petgraph::Incoming] {
            let mut by_neighbors: Vec<_> = g.neighbors_directed(n, d).collect();
            let mut by_edges: Vec<_> = g
                .edges_directed(n, d)
                .map(|e| if d == petgraph::Outgoing { e.target() } else { e.source() })
                .collect();
            by_neighbors.sort();
            by_edges.sort();
            assert_eq!(by_neighbors, by_edges, "{:?} {:?}", n, d);
        }
    }
}

#[test]
#[should_panic(expected = "even `horizontal`")]
fn axial_flat_top_loop_ew_rejects_odd_width() {
    let _ = axial_based::HexGraphLoopEW::<(), (), OddQ>::new(axial_based::HexAxialShape::new(3, 3));
}

#[test]
#[should_panic(expected = "even `horizontal`")]
fn offset_flat_top_loop_ew_rejects_odd_width() {
    let _ = offset_based::HexGraphLoopEW::<(), (), OddQ>::new(offset_based::HexOffsetShape::new(3, 3));
}

#[test]
fn flat_top_loop_ew_even_width_is_symmetric() {
    let g = axial_based::HexGraphLoopEW::<(), (), OddQ>::new(axial_based::HexAxialShape::new(4, 3));
    for a in g.node_identifiers() {
        for b in g.neighbors(a) {
            assert!(g.neighbors(b).any(|c| c == a), "{:?} -> {:?}", a, b);
        }
    }
}

#[cfg(feature = "hex2d")]
#[test]
#[should_panic(expected = "doesn't fit")]
fn hex2d_coordinate_overflow_panics() {
    use lattice_graph::hex::hex2d::{HexGraph, HexShape};
    let _ = HexGraph::<(), (), OddR, (), i8>::new(HexShape::new(200, 2));
}

#[test]
fn edge_weight_out_of_graph_is_none() {
    let g = UndirectedSquareGraph::<(), u8>::new_with(SquareShape::new(3, 3), |_| (), |_, _| 1);
    assert!(g.edge_weight(((2, 0).into(), SquareAxis::X)).is_none());
    assert!(g.edge_weight(((5, 5).into(), SquareAxis::X)).is_none());
    assert_eq!(g.edge_weight(((1, 0).into(), SquareAxis::X)), Some(&1));
}

#[test]
#[should_panic(expected = "even `horizontal`")]
fn new_uninit_validates_shape() {
    let _ = unsafe {
        axial_based::HexGraphLoopEW::<(), (), EvenQ>::new_uninit(axial_based::HexAxialShape::new(5, 2))
    };
}

#[test]
fn validate_accepts_valid_loop_ew_shapes() {
    use lattice_graph::lattice_abstract::shapes::Shape;
    axial_based::HexAxialShape::<OddQ, LoopEW>::new(4, 3).validate();
    offset_based::HexOffsetShape::<EvenQ, LoopEW>::new(4, 3).validate();
    // Point-top graphs have no restriction on the width.
    axial_based::HexAxialShape::<OddR, LoopEW>::new(3, 3).validate();
    offset_based::HexOffsetShape::<OddR, LoopEW>::new(3, 3).validate();
}

#[test]
fn double_coord_rejects_wrong_parity() {
    use lattice_graph::hex::double_coord::{DoubleCoord, DoubleCoordShape};
    use lattice_graph::lattice_abstract::shapes::Shape;
    let s = DoubleCoordShape::<OddR, (), usize, usize>::new(3, 4);
    assert!(s.to_offset(DoubleCoord::new(1, 0)).is_err());
    assert!(s.to_offset(DoubleCoord::new(0, 1)).is_err());
    assert!(s.to_offset(DoubleCoord::new(0, 0)).is_ok());
    assert!(s.to_offset(DoubleCoord::new(1, 1)).is_ok());
    // Every coordinate that converts to an offset is the one the offset converts back to.
    for h in 0..8 {
        for v in 0..5 {
            let c = DoubleCoord::new(h, v);
            if let Ok(o) = s.to_offset(c) {
                assert_eq!(s.offset_to_coordinate(o), c);
            }
        }
    }
    let g = lattice_graph::hex::double_coord::HexGraph::<(), ()>::new(s);
    assert!(g.node_weight(DoubleCoord::new(1, 0)).is_none());
    assert_eq!(g.neighbors(DoubleCoord::new(1, 0)).count(), 0);
}

#[test]
fn double_coord_parity_of_each_base() {
    use lattice_graph::hex::double_coord::{DoubleCoord, DoubleCoordShape};
    use lattice_graph::lattice_abstract::shapes::{Offset, Shape};
    macro_rules! check {
        ($b:ty, $valid:expr, $invalid:expr) => {{
            let s = DoubleCoordShape::<$b, (), usize, usize>::new(3, 4);
            let (valid, invalid): (DoubleCoord, DoubleCoord) = ($valid, $invalid);
            assert_eq!(s.offset_to_coordinate(Offset::new(0, 0)), valid);
            assert_eq!(s.to_offset(valid).ok(), Some(Offset::new(0, 0)));
            assert!(s.to_offset(invalid).is_err());
            let g = lattice_graph::lattice_abstract::LatticeGraph::<(), (), _>::new(s);
            assert!(g.node_weight(invalid).is_none());
            assert_eq!(g.neighbors(invalid).count(), 0);
        }};
    }
    // The first row (R) or column (Q) is shifted for the even shapes.
    check!(OddR, DoubleCoord::new(0, 0), DoubleCoord::new(1, 0));
    check!(EvenR, DoubleCoord::new(1, 0), DoubleCoord::new(0, 0));
    check!(OddQ, DoubleCoord::new(0, 0), DoubleCoord::new(0, 1));
    check!(EvenQ, DoubleCoord::new(0, 1), DoubleCoord::new(0, 0));
}
