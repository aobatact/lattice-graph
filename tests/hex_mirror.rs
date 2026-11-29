//! Mirrored hex graphs (`hex::mirror`).

use lattice_graph::hex::double_coord::DoubleCoord;
use lattice_graph::hex::mirror::{HexGraph, MirrorQ, MirrorR, MirrorShape};
use lattice_graph::lattice_abstract::shapes::Shape;
use petgraph::visit::*;
use std::collections::BTreeSet;

/// Hex distance in doubled coordinates. `flat_top` swaps the roles of `h` and `v`.
fn distance(a: DoubleCoord, b: DoubleCoord, flat_top: bool) -> usize {
    let (dh, dv) = (a.h().abs_diff(b.h()), a.v().abs_diff(b.v()));
    let (across, along) = if flat_top { (dv, dh) } else { (dh, dv) };
    along + across.saturating_sub(along) / 2
}

fn c(h: usize, v: usize) -> DoubleCoord {
    DoubleCoord::new(h, v)
}

/// Every pair of nodes at hex distance 1 is connected, and no other pair is.
fn check_against_distance<S>(s: S, flat_top: bool, expected_nodes: usize)
where
    S: Shape<Coordinate = DoubleCoord>,
{
    let g = lattice_graph::lattice_abstract::LatticeGraph::<(), (), S>::new(s);
    let nodes: Vec<_> = g.node_identifiers().collect();
    assert_eq!(nodes.len(), expected_nodes);
    let mut edges = 0;
    for &a in &nodes {
        let expected: BTreeSet<_> = nodes
            .iter()
            .copied()
            .filter(|&b| distance(a, b, flat_top) == 1)
            .collect();
        let actual: BTreeSet<_> = g.neighbors(a).collect();
        assert_eq!(actual, expected, "neighbors of {:?}", a);
        edges += expected.len();
    }
    assert_eq!(g.edge_count() * 2, edges);
}

#[test]
fn neighbors_are_hexes_at_distance_one() {
    for h in 1..=6 {
        for v in (0..=6).step_by(2) {
            // short rows have `h - 1` hexes and long rows have `h`.
            let n = (2 * h - 1) * (v / 2);
            check_against_distance(MirrorShape::<MirrorR>::new(h, v), false, n);
            check_against_distance(MirrorShape::<MirrorQ>::new(v, h), true, n);
        }
    }
}

#[test]
fn example_in_docs() {
    //  c - d - e
    //   \ / \ /
    //    a - b
    let g = HexGraph::<char, ()>::new_with(
        MirrorShape::new(3, 2),
        |x| match (x.h(), x.v()) {
            (1, 0) => 'a',
            (3, 0) => 'b',
            (0, 1) => 'c',
            (2, 1) => 'd',
            (4, 1) => 'e',
            _ => unreachable!("{:?}", x),
        },
        |_, _| (),
    );
    assert_eq!(g.node_count(), 5);
    assert_eq!(g.edge_count(), 7);
    let ns = |x| -> BTreeSet<_> { g.neighbors(x).collect() };
    assert_eq!(ns(c(1, 0)), [c(3, 0), c(0, 1), c(2, 1)].into_iter().collect());
    assert_eq!(ns(c(2, 1)), [c(1, 0), c(3, 0), c(0, 1), c(4, 1)].into_iter().collect());
    // Outside of the shape, and the wrong parity.
    for x in [c(5, 0), c(6, 1), c(1, 2), c(0, 0), c(1, 1)] {
        assert!(g.shape().to_offset(x).is_err(), "{:?}", x);
        assert_eq!(g.neighbors(x).count(), 0, "{:?}", x);
    }
}

#[test]
fn sizes_of_the_graph_and_the_storage() {
    let s = MirrorShape::<MirrorR>::new(3, 4);
    assert_eq!((s.h(), s.v()), (3, 4));
    assert_eq!((s.horizontal(), s.vertical()), (5, 2));
    let s = MirrorShape::<MirrorQ>::new(4, 3);
    assert_eq!((s.horizontal(), s.vertical()), (2, 5));
}

#[test]
#[should_panic(expected = "even number of rows")]
fn odd_rows_panic() {
    let _ = HexGraph::<(), ()>::new(MirrorShape::<MirrorR>::new(3, 3));
}

#[test]
#[should_panic(expected = "even number of columns")]
fn odd_columns_panic() {
    let _ = HexGraph::<(), (), MirrorQ>::new(MirrorShape::new(3, 3));
}

#[cfg(feature = "const-generic-wrap")]
#[test]
fn const_shape_is_zst() {
    use lattice_graph::hex::mirror::{ConstMirrorShape, HexGraphConst};
    assert_eq!(std::mem::size_of::<ConstMirrorShape<MirrorR, 3, 2>>(), 0);
    let g = HexGraphConst::<(), (), MirrorR, 3, 2>::new(Default::default());
    assert_eq!(g.node_count(), 5);
}
