//! Max flow algorithms of petgraph, which need `EdgeCount` and `EdgeIndexable`.

use lattice_graph::square::*;
use lattice_graph::lattice_abstract::shapes::Axis;
use petgraph::algo::ford_fulkerson;
use petgraph::data::DataMap;
use petgraph::visit::*;

/// Same graph as a `petgraph::Graph`, to compare the results with.
fn to_graph(g: &DirectedSquareGraph<(), u32>) -> (petgraph::Graph<(), u32>, impl Fn(SquareOffset) -> petgraph::graph::NodeIndex + '_) {
    let mut pg = petgraph::Graph::new();
    for _ in 0..g.node_count() {
        pg.add_node(());
    }
    let ix = move |c| petgraph::graph::NodeIndex::new(NodeIndexable::to_index(&g, c));
    for e in g.edge_references() {
        pg.add_edge(ix(e.source()), ix(e.target()), *e.weight());
    }
    (pg, ix)
}

#[test]
fn ford_fulkerson_matches_graph() {
    for (h, v) in [(1, 1), (2, 3), (4, 4), (5, 2)] {
        let g = DirectedSquareGraph::<(), u32>::new_with(
            SquareShape::new(h, v),
            |_| (),
            |c, a| (c.0.horizontal() * 3 + c.0.vertical() * 5 + a.to_index()) as u32 % 7 + 1,
        );
        let (pg, ix) = to_graph(&g);
        let (s, t) = (SquareOffset::from((0, 0)), SquareOffset::from((h - 1, v - 1)));
        let (flow, flows) = ford_fulkerson(&g, s, t);
        let (expected, _) = ford_fulkerson(&pg, ix(s), ix(t));
        assert_eq!(flow, expected, "{}x{}", h, v);
        assert_eq!(flows.len(), g.edge_bound());
        // flows of slots without an edge stay zero
        for (i, f) in flows.iter().enumerate() {
            if g.edge_weight(EdgeIndexable::from_index(&g, i)).is_none() {
                assert_eq!(*f, 0);
            }
        }
    }
}
