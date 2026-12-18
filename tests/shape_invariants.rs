//! Generic invariants that every `Shape` / `LatticeGraph` must satisfy.

use lattice_graph::hex::{axial_based, double_coord, offset_based, shapes::*};
use lattice_graph::lattice_abstract::shapes::{Axis, AxisDirection, Shape};
use lattice_graph::square::*;
use lattice_graph::lattice_abstract::LatticeGraph;
use petgraph::data::DataMap;
use petgraph::visit::*;
use std::fmt::Debug;

fn dirs<S: Shape>() -> impl Iterator<Item = <S::Axis as Axis>::Direction> {
    (0..S::Axis::UNDIRECTED_COUNT).map(|i| <S::Axis as Axis>::Direction::dir_from_index(i).unwrap())
}

fn check<S>(s: S)
where
    S: Shape + Debug + PartialEq,
    S::Coordinate: Debug,
    <S::Axis as Axis>::Direction: Copy,
{
    let ctx = format!("{:?}", s);
    lattice_graph::lattice_abstract::shapes::check_shape(&s).unwrap_or_else(|e| panic!("{}: {}", ctx, e));
    // coordinate <-> offset <-> index
    let g = LatticeGraph::<S::Coordinate, String, S>::new_with(
        s.clone(),
        |c| c,
        |c, a| format!("{:?}/{}", c, a.to_index()),
    );
    let nodes: Vec<_> = g.node_identifiers().collect();
    assert_eq!(nodes.len(), s.node_count(), "{}", ctx);
    assert_eq!(g.node_identifiers().len(), s.node_count(), "{}", ctx);
    assert_eq!(g.node_references().len(), s.node_count(), "{}", ctx);
    for (i, &c) in nodes.iter().enumerate() {
        let o = s.to_offset(c).unwrap();
        assert_eq!(s.offset_to_coordinate(o), c, "{}", ctx);
        assert_eq!(s.offset_to_index(o), i, "{}", ctx);
        assert_eq!(s.index_to_offset(i), o, "{}", ctx);
        assert_eq!(g.node_weight(c), Some(&c), "{}", ctx);
    }

    let mut edge_ends = 0;
    for &c in &nodes {
        let o = s.to_offset(c).unwrap();
        let mut expect_neighbors = vec![];
        for d in dirs::<S>() {
            let m = s.move_coord(c, d);
            let mo = s.move_offset(o, &d);
            match m {
                Ok(t) => {
                    let to = s
                        .to_offset(t)
                        .unwrap_or_else(|_| panic!("{}: move {:?} {:?} -> invalid {:?}", ctx, c, d, t));
                    assert_eq!(mo.ok(), Some(to), "{}: move_offset {:?} {:?}", ctx, c, d);
                    let back = s.move_coord(t, S::Axis::reverse_direction(&d)).ok();
                    assert_eq!(back, Some(c), "{}: reverse move {:?} {:?}", ctx, c, d);
                    let gd = s.get_direction(c, t).expect("get_direction");
                    assert_eq!(s.move_coord(c, gd).ok(), Some(t), "{}", ctx);
                    assert!(s.is_neighbor(c, t), "{}", ctx);
                    expect_neighbors.push(t);
                }
                Err(_) => assert!(mo.is_err(), "{}: move_offset should fail {:?} {:?}", ctx, c, d),
            }
        }
        let ns: Vec<_> = g.neighbors(c).collect();
        assert_eq!(ns, expect_neighbors, "{}: neighbors {:?}", ctx, c);

        for e in g.edges(c) {
            assert_eq!(e.source(), c);
            let w = g.edge_weight(e.id()).expect("edge_weight by id");
            assert_eq!(w, e.weight(), "{}", ctx);
            edge_ends += 1;
        }
        assert_eq!(g.edges(c).count(), ns.len(), "{}", ctx);
        for e in g.edges_directed(c, petgraph::Direction::Incoming) {
            assert_eq!(e.target(), c, "{}", ctx);
            assert_eq!(g.edge_weight(e.id()), Some(e.weight()), "{}", ctx);
        }
        for e in g.edges_directed(c, petgraph::Direction::Outgoing) {
            assert_eq!(e.source(), c, "{}", ctx);
            assert_eq!(g.edge_weight(e.id()), Some(e.weight()), "{}", ctx);
        }
    }

    let er: Vec<_> = g.edge_references().collect();
    let factor = if S::Axis::DIRECTED { 1 } else { 2 };
    assert_eq!(er.len() * factor, edge_ends, "{}: edge_references", ctx);
    assert_eq!(g.edge_count(), er.len(), "{}: edge_count", ctx);
    // edge indices: unique, below the bound, and round-trip
    let mut seen = vec![false; g.edge_bound()];
    for e in &er {
        let i = EdgeIndexable::to_index(&g, e.id());
        assert!(!std::mem::replace(&mut seen[i], true), "{}: duplicated edge index {}", ctx, i);
        assert!(EdgeIndexable::from_index(&g, i) == e.id(), "{}: edge index {}", ctx, i);
    }
    for (i, &has_edge) in seen.iter().enumerate() {
        let id = EdgeIndexable::from_index(&g, i);
        assert_eq!(EdgeIndexable::to_index(&g, id), i, "{}", ctx);
        assert_eq!(g.edge_weight(id).is_some(), has_edge, "{}: edge slot {}", ctx, i);
    }
    let (lo, hi) = g.edge_references().size_hint();
    assert!(lo <= er.len() && hi.map_or(true, |h| er.len() <= h), "{}", ctx);
    for e in &er {
        assert_eq!(g.edge_weight(e.id()), Some(e.weight()), "{}", ctx);
    }

    // clone / eq / drop with heap-allocated weights
    let g2 = g.clone();
    assert!(g == g2, "{}", ctx);
    let _ = format!("{:?}", g2);
    drop(g2);

    // visit map
    let mut vm = g.visit_map();
    for &c in &nodes {
        assert!(vm.visit(c));
        assert!(!vm.visit(c));
        assert!(vm.is_visited(&c));
    }
    g.reset_map(&mut vm);
    assert!(nodes.iter().all(|c| !vm.is_visited(c)));
}

fn sizes() -> impl Iterator<Item = (usize, usize)> {
    let max = if cfg!(miri) { 2 } else { 6 };
    (1..=max).flat_map(move |h| (1..=max).map(move |v| (h, v)))
}

#[test]
fn square() {
    for (h, v) in sizes() {
        check(SquareShape::<petgraph::Undirected>::new(h, v));
        check(SquareShape::<petgraph::Directed>::new(h, v));
        check(SquareShape::<petgraph::Undirected, LoopX>::new(h, v));
        check(SquareShape::<petgraph::Undirected, LoopY>::new(h, v));
        check(SquareShape::<petgraph::Undirected, LoopXY>::new(h, v));
        check(SquareShape::<petgraph::Directed, LoopX>::new(h, v));
        check(SquareShape::<petgraph::Directed, LoopY>::new(h, v));
        check(SquareShape::<petgraph::Directed, LoopXY>::new(h, v));
        check(SquareDiagonalShape::<petgraph::Undirected>::new(h, v));
        check(SquareDiagonalShape::<petgraph::Directed>::new(h, v));
    }
}

macro_rules! check_all_bases {
    ($shape:ident, $loop:ty, [$($b:ty),*]) => {
        for (h, v) in sizes() {
            $( check(<$shape<$b, $loop, usize, usize>>::new(h, v)); )*
        }
    };
}

#[test]
fn hex_axial() {
    check_all_bases!(HexAxialShape, (), [OddR, EvenR, OddQ, EvenQ]);
}

#[test]
fn hex_axial_directed() {
    check_all_bases!(HexAxialShape, (), [DirectedMarker<OddR>, DirectedMarker<EvenR>, DirectedMarker<OddQ>, DirectedMarker<EvenQ>]);
}

#[test]
fn hex_axial_loop_ew() {
    check_all_bases!(HexAxialShape, LoopEW, [OddR, EvenR]);
    for (h, v) in sizes().filter(|(h, _)| h % 2 == 0) {
        check(HexAxialShape::<OddQ, LoopEW, usize, usize>::new(h, v));
        check(HexAxialShape::<EvenQ, LoopEW, usize, usize>::new(h, v));
    }
}

#[test]
fn hex_offset() {
    check_all_bases!(HexOffsetShape, (), [OddR, EvenR, OddQ, EvenQ]);
}

#[test]
fn hex_offset_directed() {
    check_all_bases!(HexOffsetShape, (), [DirectedMarker<OddR>, DirectedMarker<EvenR>, DirectedMarker<OddQ>, DirectedMarker<EvenQ>]);
}

#[test]
fn hex_offset_loop_ew() {
    check_all_bases!(HexOffsetShape, LoopEW, [OddR, EvenR]);
    // flat-top hex can be looped in E-W only when the width is even.
    for (h, v) in sizes().filter(|(h, _)| h % 2 == 0) {
        check(HexOffsetShape::<OddQ, LoopEW, usize, usize>::new(h, v));
        check(HexOffsetShape::<EvenQ, LoopEW, usize, usize>::new(h, v));
    }
}

#[test]
fn hex_double_coord() {
    for (h, v) in sizes() {
        check(DoubleCoordShape::<OddR, (), usize, usize>::new(h, v));
        check(DoubleCoordShape::<EvenR, (), usize, usize>::new(h, v));
        check(DoubleCoordShape::<OddQ, (), usize, usize>::new(h, v));
        check(DoubleCoordShape::<EvenQ, (), usize, usize>::new(h, v));
    }
}

#[test]
fn hex_mirror() {
    use lattice_graph::hex::mirror::{MirrorQ, MirrorR, MirrorShape};
    for (h, v) in sizes() {
        if v % 2 == 0 {
            check(MirrorShape::<MirrorR>::new(h, v));
        }
        if h % 2 == 0 {
            check(MirrorShape::<MirrorQ>::new(h, v));
        }
    }
}

use axial_based::HexAxialShape;
use double_coord::DoubleCoordShape;
use offset_based::HexOffsetShape;

/// Neighbor table as offsets: `table[node_index][dir_index]`.
fn offset_table<S: Shape>(s: &S) -> Vec<Vec<Option<(usize, usize)>>> {
    (0..s.node_count())
        .map(|i| {
            let c = s.index_to_coordinate(i);
            dirs::<S>()
                .map(|d| {
                    s.move_coord(c, d)
                        .ok()
                        .map(|t| s.to_offset(t).unwrap())
                        .map(|o| (o.horizontal(), o.vertical()))
                })
                .collect()
        })
        .collect()
}

macro_rules! same_layout {
    ($a:expr, $b:expr) => {{
        let (a, b) = ($a, $b);
        assert_eq!(offset_table(&a), offset_table(&b), "{:?} vs {:?}", a, b);
    }};
}

#[test]
fn hex_representations_agree() {
    for (h, v) in sizes() {
        same_layout!(
            HexAxialShape::<OddR, (), usize, usize>::new(h, v),
            HexOffsetShape::<OddR, (), usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<EvenR, (), usize, usize>::new(h, v),
            HexOffsetShape::<EvenR, (), usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<OddQ, (), usize, usize>::new(h, v),
            HexOffsetShape::<OddQ, (), usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<EvenQ, (), usize, usize>::new(h, v),
            HexOffsetShape::<EvenQ, (), usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<OddR, LoopEW, usize, usize>::new(h, v),
            HexOffsetShape::<OddR, LoopEW, usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<EvenR, LoopEW, usize, usize>::new(h, v),
            HexOffsetShape::<EvenR, LoopEW, usize, usize>::new(h, v)
        );
        if h % 2 == 0 {
            same_layout!(
                HexAxialShape::<OddQ, LoopEW, usize, usize>::new(h, v),
                HexOffsetShape::<OddQ, LoopEW, usize, usize>::new(h, v)
            );
            same_layout!(
                HexAxialShape::<EvenQ, LoopEW, usize, usize>::new(h, v),
                HexOffsetShape::<EvenQ, LoopEW, usize, usize>::new(h, v)
            );
        }
        same_layout!(
            HexAxialShape::<OddR, (), usize, usize>::new(h, v),
            DoubleCoordShape::<OddR, (), usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<EvenR, (), usize, usize>::new(h, v),
            DoubleCoordShape::<EvenR, (), usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<OddQ, (), usize, usize>::new(h, v),
            DoubleCoordShape::<OddQ, (), usize, usize>::new(h, v)
        );
        same_layout!(
            HexAxialShape::<EvenQ, (), usize, usize>::new(h, v),
            DoubleCoordShape::<EvenQ, (), usize, usize>::new(h, v)
        );
        #[cfg(feature = "hex2d")]
        same_layout!(
            HexAxialShape::<OddR, (), usize, usize>::new(h, v),
            lattice_graph::hex::hex2d::HexShape::<OddR, (), i32, usize, usize>::new(h, v)
        );
    }
}
