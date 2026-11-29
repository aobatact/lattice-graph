use lattice_graph::hex::axial_based::*;
use lattice_graph::lattice_abstract::square::*;
use petgraph::visit::*;
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn edge_references_count_undirected_square() {
    let g = UndirectedSquareGraph::<(), ()>::new(SquareShape::new(4, 3));
    // horizontal edges: 3*3, vertical edges: 4*2
    assert_eq!(g.edge_references().count(), 9 + 8);
}

#[test]
fn edge_references_count_directed_square() {
    let g = DirectedSquareGraph::<(), ()>::new(SquareShape::new(4, 3));
    assert_eq!(g.edge_references().count(), (9 + 8) * 2);
}

#[test]
fn edge_references_count_hex() {
    let g = HexGraph::<(), (), OddR>::new(HexAxialShape::new(5, 5));
    let by_nodes: usize = g.node_identifiers().map(|n| g.edges(n).count()).sum();
    assert_eq!(g.edge_references().count() * 2, by_nodes);
}

#[derive(Clone)]
struct Counted(Rc<Cell<isize>>);
impl Counted {
    fn new(c: &Rc<Cell<isize>>) -> Self {
        c.set(c.get() + 1);
        Counted(c.clone())
    }
}
impl Drop for Counted {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

#[test]
fn drop_edges_exactly_once() {
    let c = Rc::new(Cell::new(0));
    {
        let _g = UndirectedSquareGraph::<(), Counted>::new_with(
            SquareShape::new(4, 3),
            |_| (),
            |_, _| Counted::new(&c),
        );
        assert_eq!(c.get(), 17);
    }
    assert_eq!(c.get(), 0);
}

#[test]
fn clone_with_drop_edges() {
    let g = UndirectedSquareGraph::<String, String>::new_with(
        SquareShape::new(4, 3),
        |n| format!("{:?}", n),
        |n, a| format!("{:?}{:?}", n, a),
    );
    let g2 = g.clone();
    assert_eq!(
        g.edge_references().map(|e| e.weight().clone()).collect::<Vec<_>>(),
        g2.edge_references().map(|e| e.weight().clone()).collect::<Vec<_>>()
    );
}

#[test]
fn node_references_len() {
    let g = UndirectedSquareGraph::<(), ()>::new(SquareShape::new(4, 3));
    assert_eq!(g.node_references().len(), 12);
}

#[test]
fn unvisit_returns_previous_state() {
    let g = UndirectedSquareGraph::<(), ()>::new(SquareShape::new(4, 3));
    let mut m = g.visit_map();
    let n = SquareOffset::from((1, 2));
    assert!(!m.unvisit(n));
    assert!(m.visit(n));
    assert!(m.unvisit(n));
    assert!(!m.is_visited(&n));
}

#[test]
fn empty_vertical() {
    let g = UndirectedSquareGraph::<(), ()>::new(SquareShape::new(3, 0));
    assert_eq!(g.node_identifiers().count(), 0);
    assert_eq!(g.edge_references().count(), 0);
}

#[test]
fn new_raw_layout_and_drop() {
    use petgraph::data::DataMap;
    let c = Rc::new(Cell::new(0));
    {
        let (h, v) = (3, 2);
        // row-major: the index of (x, y) is x * v + y
        let nodes: Vec<usize> = (0..h * v).map(|i| (i / v) * 10 + i % v).collect();
        let edges: Vec<Counted> = (0..h * v * 2).map(|_| Counted::new(&c)).collect();
        assert_eq!(c.get(), 12);
        let g = lattice_graph::lattice_abstract::LatticeGraph::<usize, Counted, SquareShape>::new_raw(
            nodes,
            edges,
            SquareShape::new(h, v),
        );
        // invalid edges (2 for X at the right border, 3 for Y at the top border) are dropped.
        assert_eq!(c.get(), 7);
        let ns: Vec<_> = g.node_references().map(|(_, w)| *w).collect();
        assert_eq!(ns, vec![0, 1, 10, 11, 20, 21]);
        assert_eq!(g.node_weight(SquareOffset::from((2, 1))), Some(&21));
    }
    assert_eq!(c.get(), 0);
}

#[test]
#[should_panic(expected = "the length of `edges` doesn't match the shape")]
fn new_raw_rejects_wrong_length() {
    let _ = lattice_graph::lattice_abstract::LatticeGraph::<(), (), SquareShape>::new_raw(
        vec![(); 6],
        vec![(); 11],
        SquareShape::new(3, 2),
    );
}
