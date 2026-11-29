//! Looped square graphs. Ported from the tests of the removed `square::SquareGraph`.

use lattice_graph::square::*;
use petgraph::data::DataMap;
use petgraph::visit::*;

fn weights<L: SquareLoop>() -> UndirectedSquareGraph<usize, i32, L>
where
    SquareShape<petgraph::Undirected, L>: lattice_graph::lattice_abstract::shapes::Shape<
        Coordinate = SquareOffset,
        Axis = SquareAxis,
    >,
{
    UndirectedSquareGraph::<usize, i32, L>::new_with(
        SquareShape::new(4, 3),
        |c| c.0.horizontal() + 2 * c.0.vertical(),
        |c, a| {
            let w = (c.0.horizontal() + 2 * c.0.vertical()) as i32;
            if a == SquareAxis::X { w } else { -w }
        },
    )
}

fn ew<L: SquareLoop>(g: &UndirectedSquareGraph<usize, i32, L>, x: usize, y: usize, a: SquareAxis) -> Option<i32>
where
    SquareShape<petgraph::Undirected, L>: lattice_graph::lattice_abstract::shapes::Shape<
        Coordinate = SquareOffset,
        Axis = SquareAxis,
    >,
{
    g.edge_weight(((x, y).into(), a)).copied()
}

#[test]
fn loop_x() {
    let g = weights::<LoopX>();
    assert_eq!(g.node_weight((3, 0).into()), Some(&3));
    assert_eq!(g.node_weight((4, 0).into()), None);
    assert_eq!(g.node_weight((0, 3).into()), None);
    assert_eq!(ew(&g, 0, 0, SquareAxis::X), Some(0));
    assert_eq!(ew(&g, 0, 2, SquareAxis::Y), None);
    // The edge from the right edge wraps to the left edge.
    assert_eq!(ew(&g, 3, 0, SquareAxis::X), Some(3));
    assert_eq!(ew(&g, 3, 1, SquareAxis::X), Some(5));
    assert_eq!(ew(&g, 3, 0, SquareAxis::Y), Some(-3));
}

#[test]
fn loop_y() {
    let g = weights::<LoopY>();
    assert_eq!(ew(&g, 0, 2, SquareAxis::Y), Some(-4));
    assert_eq!(ew(&g, 3, 0, SquareAxis::X), None);
    assert_eq!(ew(&g, 3, 1, SquareAxis::X), None);
    assert_eq!(ew(&g, 3, 0, SquareAxis::Y), Some(-3));
}

#[test]
fn loop_xy() {
    let g = weights::<LoopXY>();
    assert_eq!(ew(&g, 0, 2, SquareAxis::Y), Some(-4));
    assert_eq!(ew(&g, 3, 0, SquareAxis::X), Some(3));
    assert_eq!(ew(&g, 3, 1, SquareAxis::X), Some(5));
    assert_eq!(ew(&g, 3, 0, SquareAxis::Y), Some(-3));
}

#[test]
fn neighbors_loop_xy() {
    let g = UndirectedSquareGraph::<(), (), LoopXY>::new(SquareShape::new(3, 5));
    let n = |x: usize, y: usize| {
        let mut v: Vec<(usize, usize)> = g
            .neighbors((x, y).into())
            .map(|c| (c.0.horizontal(), c.0.vertical()))
            .collect();
        v.sort();
        v
    };
    assert_eq!(n(0, 0), [(0, 1), (0, 4), (1, 0), (2, 0)]);
    assert_eq!(n(0, 4), [(0, 0), (0, 3), (1, 4), (2, 4)]);
    assert_eq!(n(2, 0), [(0, 0), (1, 0), (2, 1), (2, 4)]);
    assert_eq!(n(2, 4), [(0, 4), (1, 4), (2, 0), (2, 3)]);
    assert_eq!(n(1, 2), [(0, 2), (1, 1), (1, 3), (2, 2)]);
}

#[test]
fn is_adjacent_across_the_loop() {
    let g = UndirectedSquareGraph::<(), (), LoopX>::new(SquareShape::new(3, 3));
    assert!(g.is_adjacent(&(), (0, 1).into(), (2, 1).into()));
    assert!(g.is_adjacent(&(), (2, 1).into(), (0, 1).into()));
    assert!(!g.is_adjacent(&(), (0, 0).into(), (0, 2).into()));
    // Out of the graph, even though it would wrap.
    assert!(!g.is_adjacent(&(), (3, 1).into(), (0, 1).into()));
    assert_eq!(g.neighbors((3, 1).into()).count(), 0);
}

#[test]
fn edge_count_with_loops() {
    // Every node has an X edge and a Y edge.
    let g = UndirectedSquareGraph::<(), (), LoopXY>::new(SquareShape::new(4, 3));
    assert_eq!(g.edge_references().count(), 4 * 3 * 2);
    assert_eq!(g.edge_count(), 4 * 3 * 2);
    let g = DirectedSquareGraph::<(), (), LoopXY>::new(SquareShape::new(4, 3));
    assert_eq!(g.edge_references().count(), 4 * 3 * 4);
    assert_eq!(g.edge_count(), 4 * 3 * 4);
}

#[test]
fn size_one_loop_is_self_loop() {
    let g = UndirectedSquareGraph::<(), (), LoopX>::new(SquareShape::new(1, 2));
    assert!(g.neighbors((0, 0).into()).any(|c| c == (0, 0)));
}

#[test]
fn edge_count_per_loop() {
    // 4x3: 3 * 3 edges along X and 4 * 2 along Y, plus one per row / column for each loop.
    assert_eq!(weights::<()>().edge_count(), 17);
    assert_eq!(weights::<LoopX>().edge_count(), 20);
    assert_eq!(weights::<LoopY>().edge_count(), 21);
    assert_eq!(weights::<LoopXY>().edge_count(), 24);
}
