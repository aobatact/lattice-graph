use std::iter::FusedIterator;

use petgraph::visit::{
    IntoNodeIdentifiers, IntoNodeReferences, NodeCompactIndexable, NodeIndexable,
};

use super::*;

/// Iterate all index of [`LatticeGraph`]. See [`IntoNodeIdentifiers`].
#[derive(Clone, Debug)]
pub struct NodeIndices<S> {
    current_offset: shapes::Offset,
    s: S,
}

impl<S: shapes::Shape> Iterator for NodeIndices<S> {
    type Item = <S as Shape>::Coordinate;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_offset.horizontal >= self.s.horizontal() {
            return None;
        }
        
        let coord = self.s.offset_to_coordinate(self.current_offset);
        
        // Move to next position (row-major order for cache efficiency)
        self.current_offset.vertical += 1;
        if self.current_offset.vertical >= self.s.vertical() {
            self.current_offset.vertical = 0;
            self.current_offset.horizontal += 1;
        }
        
        Some(coord)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = remaining_nodes(&self.s, self.current_offset);
        (remaining, Some(remaining))
    }
}

impl<S: shapes::Shape> FusedIterator for NodeIndices<S> {}

/// Initial horizontal offset for row-major iteration. If the shape has no node, start at the end.
#[inline]
pub(crate) fn start_horizontal<S: Shape>(s: &S) -> usize {
    if s.vertical() == 0 {
        s.horizontal()
    } else {
        0
    }
}

#[inline]
pub(crate) fn remaining_nodes<S: Shape>(s: &S, current: Offset) -> usize {
    if current.horizontal < s.horizontal() {
        (s.horizontal() - current.horizontal) * s.vertical() - current.vertical
    } else {
        0
    }
}

impl<S: shapes::Shape> ExactSizeIterator for NodeIndices<S> {}

impl<N, E, S: Shape> IntoNodeIdentifiers for &LatticeGraph<N, E, S> {
    type NodeIdentifiers = NodeIndices<S>;

    fn node_identifiers(self) -> Self::NodeIdentifiers {
        NodeIndices {
            current_offset: shapes::Offset::new(start_horizontal(&self.s), 0),
            s: self.s.clone(),
        }
    }
}

/// Iterate all nodes of [`LatticeGraph`]. See [`IntoNodeReferences`].
pub struct NodeReferences<'a, N, E, S: Shape> {
    s: &'a S,
    nodes: std::slice::Iter<'a, N>,
    current_offset: shapes::Offset,
    e: PhantomData<fn() -> E>,
}

impl<'a, N, E, S: Shape> Iterator for NodeReferences<'a, N, E, S> {
    type Item = (<S as Shape>::Coordinate, &'a N);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        // Nodes are stored in the same row-major order as the iteration.
        let node_ref = self.nodes.next()?;
        let coord = self.s.offset_to_coordinate(self.current_offset);

        self.current_offset.vertical += 1;
        if self.current_offset.vertical >= self.s.vertical() {
            self.current_offset.vertical = 0;
            self.current_offset.horizontal += 1;
        }

        Some((coord, node_ref))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.nodes.size_hint()
    }
}

impl<'a, N, E, S: Shape> FusedIterator for NodeReferences<'a, N, E, S> {}

impl<'a, N, E, S: Shape> ExactSizeIterator for NodeReferences<'a, N, E, S> {}

impl<'a, N, E, S: Shape> IntoNodeReferences for &'a LatticeGraph<N, E, S> {
    type NodeRef = (<S as Shape>::Coordinate, &'a N);

    type NodeReferences = NodeReferences<'a, N, E, S>;

    fn node_references(self) -> Self::NodeReferences {
        // SAFETY: the node storage is always in standard layout.
        let nodes = unsafe { self.nodes.as_slice().unwrap_unchecked() };
        NodeReferences {
            s: &self.s,
            nodes: nodes.iter(),
            current_offset: shapes::Offset::new(0, 0),
            e: PhantomData,
        }
    }
}

impl<N, E, S: Shape> NodeCount for LatticeGraph<N, E, S> {
    #[inline]
    fn node_count(&self) -> usize {
        self.s.node_count()
    }
}

impl<N, E, S: Shape> NodeIndexable for LatticeGraph<N, E, S> {
    #[inline]
    fn node_bound(&self) -> usize {
        self.s.node_count()
    }

    #[inline]
    fn to_index(&self, a: Self::NodeId) -> usize {
        self.s.to_index(a).unwrap()
    }

    #[inline]
    fn from_index(&self, i: usize) -> Self::NodeId {
        self.s.index_to_coordinate(i)
    }
}

impl<N, E, S: Shape> NodeCompactIndexable for LatticeGraph<N, E, S> {}
