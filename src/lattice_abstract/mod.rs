//! Module for Abstract 2D Lattice Graph. It is used inside by other lattice graph in other modules like [`hex`](`crate::hex`).
//! Use it when you want to define your own lattice graph, or to use the concreate visit iterator structs for traits in [`visit`](`petgraph::visit`).

use fixedbitset::FixedBitSet;
use petgraph::{
    data::{DataMap, DataMapMut},
    visit::{Data, EdgeCount, EdgeIndexable, GraphBase, GraphProp, NodeCount, VisitMap, Visitable},
    EdgeType,
};
use std::{marker::PhantomData, mem::MaybeUninit};

mod edges;
pub use edges::{EdgeReference, EdgeReferences, Edges, EdgesDirected};
mod neighbors;
pub use neighbors::*;
mod nodes;
pub use nodes::*;
pub mod shapes;
pub(crate) use shapes::*;
/// Moved to [`crate::square`].
#[deprecated(since = "0.8.1", note = "moved to `lattice_graph::square`")]
pub mod square {
    #[doc(no_inline)]
    pub use crate::square::*;
}

/// Abstract Lattice Graph.
/// It holds the node and edge weight data.
/// The actural behaviour is dependent on [`Shape`](`shapes::Shape`).
pub struct LatticeGraph<N, E, S: Shape> {
    /// Node weights in row-major order. See [`Self::node_index`].
    nodes: Box<[N]>,
    /// Edge weights in row-major order. See [`Self::edge_index`].
    /// Only the slots whose edge exists (see [`Self::has_edge_at`]) are initialized.
    edges: Box<[MaybeUninit<E>]>,
    s: S,
}

/// Allocates a slice of `len` uninitialized values.
fn uninit_slice<T>(len: usize) -> Box<[MaybeUninit<T>]> {
    let mut v = Vec::with_capacity(len);
    // SAFETY: `MaybeUninit` doesn't need to be initialized, and the capacity is `len`.
    unsafe { v.set_len(len) };
    v.into_boxed_slice()
}

/// `Box::<[MaybeUninit<T>]>::assume_init`, which needs Rust 1.82.
///
/// # Safety
///
/// Every value in `b` must be initialized.
unsafe fn assume_init_slice<T>(b: Box<[MaybeUninit<T>]>) -> Box<[T]> {
    // SAFETY: `MaybeUninit<T>` has the same layout as `T`, and the values are initialized.
    unsafe { Box::from_raw(Box::into_raw(b) as *mut [T]) }
}

/// Node and edge slot counts of the shape.
fn storage_len<S: Shape>(s: &S) -> (usize, usize) {
    let nodes = s
        .horizontal()
        .checked_mul(s.vertical())
        .expect("the node count overflows `usize`");
    let edges = nodes
        .checked_mul(S::Axis::COUNT)
        .expect("the edge count overflows `usize`");
    (nodes, edges)
}

impl<N, E, S: Shape> LatticeGraph<N, E, S> {
    /// Creates a graph from raw data in row-major order. This api might change.
    ///
    /// `nodes[h * vertical + v]` is the weight of the node at the offset `(h, v)`, and
    /// `edges[(h * vertical + v) * S::Axis::COUNT + axis]` is the weight of the edge
    /// from that node in the axis.
    /// Edge weights in the slots where no edge exists are dropped.
    ///
    /// # Panics
    ///
    /// Panics if the length of `nodes` or `edges` doesn't match the shape.
    #[doc(hidden)]
    pub fn new_raw(nodes: Vec<N>, edges: Vec<E>, s: S) -> Self {
        s.validate();
        let (node_len, edge_len) = storage_len(&s);
        assert_eq!(nodes.len(), node_len, "the length of `nodes` doesn't match the shape");
        assert_eq!(edges.len(), edge_len, "the length of `edges` doesn't match the shape");
        // SAFETY: `MaybeUninit<E>` has the same layout as `E`.
        let mut edges = unsafe {
            Box::from_raw(Box::into_raw(edges.into_boxed_slice()) as *mut [MaybeUninit<E>])
        };
        if std::mem::needs_drop::<E>() {
            for (i, e) in edges.iter_mut().enumerate() {
                let (offset, j) = Self::edge_slot(&s, i);
                if !Self::has_edge_at(&s, offset, j) {
                    // SAFETY: every slot is initialized, and this one is dropped only here.
                    unsafe { e.assume_init_drop() };
                }
            }
        }
        Self {
            nodes: nodes.into_boxed_slice(),
            edges,
            s,
        }
    }

    /// Index of the node at `offset` in the node storage. `offset` must be inside the shape.
    #[inline(always)]
    fn node_index(s: &S, offset: Offset) -> usize {
        offset.horizontal * s.vertical() + offset.vertical
    }

    /// Index of the edge slot `(offset, axis_index)` in the edge storage.
    /// `offset` must be inside the shape and `axis_index` must be less than `S::Axis::COUNT`.
    #[inline(always)]
    fn edge_index(s: &S, offset: Offset, axis_index: usize) -> usize {
        Self::node_index(s, offset) * S::Axis::COUNT + axis_index
    }

    /// Inverse of [`Self::edge_index`].
    #[inline]
    fn edge_slot(s: &S, index: usize) -> (Offset, usize) {
        let node = index / S::Axis::COUNT;
        let v = s.vertical();
        (Offset::new(node / v, node % v), index % S::Axis::COUNT)
    }

    /// Whether the edge slot `(offset, axis_index)` holds a valid edge.
    #[inline(always)]
    fn has_edge_at(s: &S, offset: Offset, axis_index: usize) -> bool {
        let a = unsafe { <S::Axis as Axis>::from_index_unchecked(axis_index) };
        s.move_offset(offset, &a.forward()).is_ok()
    }

    /// Iterate over all the valid edge slots in storage order.
    #[inline]
    fn valid_edges(&self) -> impl Iterator<Item = ((usize, usize, usize), &E)> + '_ {
        let s = &self.s;
        self.edges.iter().enumerate().filter_map(move |(i, e)| {
            let (o, j) = Self::edge_slot(s, i);
            // SAFETY: the slot is valid, so it is initialized.
            Self::has_edge_at(s, o, j)
                .then(|| ((o.horizontal, o.vertical, j), unsafe { e.assume_init_ref() }))
        })
    }

    /// Creates a graph with uninitalized node and edge weight data.
    /// It is extremely unsafe so should use with [`MaybeUninit`](`core::mem::MaybeUninit`) and use [`assume_init`](`Self::assume_init`).
    ///
    /// # Safety
    ///
    /// The returned graph contains uninitialized memory. The caller must properly initialize
    /// all nodes and edges before calling `assume_init`, or use the graph only with
    /// MaybeUninit-safe operations.
    pub unsafe fn new_uninit(s: S) -> LatticeGraph<MaybeUninit<N>, MaybeUninit<E>, S> {
        s.validate();
        let (node_len, edge_len) = storage_len(&s);
        LatticeGraph {
            nodes: uninit_slice(node_len),
            edges: uninit_slice(edge_len),
            s,
        }
    }

    /// Creates a graph with node and edge weight data set to [`default`](`Default::default`).
    pub fn new(s: S) -> Self
    where
        N: Default,
        E: Default,
    {
        Self::new_with(s, |_| N::default(), |_, _| E::default())
    }

    /// Creates a graph with node and edge weight data from the coordinate.
    pub fn new_with<FN, FE>(s: S, mut n: FN, mut e: FE) -> Self
    where
        FN: FnMut(S::Coordinate) -> N,
        FE: FnMut(S::Coordinate, S::Axis) -> E, // change to E ?
    {
        let mut uninit = unsafe { Self::new_uninit(s) };
        let s = &uninit.s;
        let nodes = &mut uninit.nodes;
        let edges = &mut uninit.edges;
        // Iterate in row-major order for better cache efficiency
        for h in 0..s.horizontal() {
            for v in 0..s.vertical() {
                let offset = shapes::Offset::new(h, v);
                let c = s.offset_to_coordinate(offset);
                // SAFETY: (h, v) is in bounds.
                unsafe { nodes.get_unchecked_mut(Self::node_index(s, offset)) }.write(n(c));
                for j in 0..S::Axis::COUNT {
                    if !Self::has_edge_at(s, offset, j) {
                        continue;
                    }
                    let a = unsafe { <S::Axis as Axis>::from_index_unchecked(j) };
                    let ex = e(c, a);
                    // SAFETY: (h, v, j) is in bounds.
                    unsafe { edges.get_unchecked_mut(Self::edge_index(s, offset, j)) }
                        .write(MaybeUninit::new(ex));
                }
            }
        }
        unsafe { uninit.assume_init() }
    }

    /// Get a reference to the lattice graph's s.
    pub fn shape(&self) -> &S {
        &self.s
    }
}

impl<N, E, S: Shape + Default> LatticeGraph<N, E, S> {
    /// Creates a graph with node and edge weight data set to [`default`](`Default::default`) with [`Shape`] from default.
    pub fn new_s() -> Self
    where
        N: Default,
        E: Default,
    {
        Self::new(S::default())
    }

    /// Creates a graph with uninitalized node and edge weight data with [`Shape`] from default.
    /// It is extremely unsafe so should use with [`MaybeUninit`](`core::mem::MaybeUninit`) and use [`assume_init`](`Self::assume_init`).
    ///
    /// # Safety
    ///
    /// The returned graph contains uninitialized memory. The caller must properly initialize
    /// all nodes and edges before calling `assume_init`, or use the graph only with
    /// MaybeUninit-safe operations.
    pub unsafe fn new_uninit_s() -> LatticeGraph<MaybeUninit<N>, MaybeUninit<E>, S> {
        Self::new_uninit(S::default())
    }

    /// Creates a graph with node and edge weight data from the coordinate with [`Shape`] from default.
    pub fn new_with_s<FN, FE>(n: FN, e: FE) -> Self
    where
        FN: FnMut(S::Coordinate) -> N,
        FE: FnMut(S::Coordinate, S::Axis) -> E,
    {
        Self::new_with(S::default(), n, e)
    }
}

impl<N, E, S: Shape> LatticeGraph<MaybeUninit<N>, MaybeUninit<E>, S> {
    /**
    Assume the underlying nodes and edges to be initialized.
    ```
    # use lattice_graph::hex::axial_based::*;
    # use core::mem::MaybeUninit;
    # use petgraph::data::*;
    let mut hex = unsafe { HexGraph::<f32, (), OddR>::new_uninit(HexAxialShape::new(5, 5)) };
    for i in 0..5{
        for j in 0..5{
            let offset = Offset::new(i, j);
            let coord = hex.shape().offset_to_coordinate(offset);
            if let Some(ref mut n) = hex.node_weight_mut(coord){
                **n = MaybeUninit::new((i + j) as f32);
            }
        }
    }
    let hex_init = unsafe{ hex.assume_init() };
    ```
    */
    ///
    /// # Safety
    ///
    /// The caller must ensure that all nodes and edges in the graph have been properly
    /// initialized. Calling this on a graph with any uninitialized data results in
    /// undefined behavior.
    pub unsafe fn assume_init(self) -> LatticeGraph<N, E, S> {
        let md = std::mem::ManuallyDrop::new(self);
        LatticeGraph {
            nodes: assume_init_slice(core::ptr::read(&md.nodes)),
            // `MaybeUninit<MaybeUninit<E>>` -> `MaybeUninit<E>`, which is always valid.
            edges: assume_init_slice(core::ptr::read(&md.edges)),
            s: core::ptr::read(&md.s),
        }
    }
}

impl<N, E, S: Shape> Drop for LatticeGraph<N, E, S> {
    fn drop(&mut self) {
        // Edge storage is `MaybeUninit`, so drop only the valid (initialized) edges here.
        if std::mem::needs_drop::<E>() {
            let s = &self.s;
            for (i, e) in self.edges.iter_mut().enumerate() {
                let (offset, j) = Self::edge_slot(s, i);
                if Self::has_edge_at(s, offset, j) {
                    // SAFETY: the slot is valid, so it is initialized, and it is dropped only once here.
                    unsafe { e.assume_init_drop() };
                }
            }
        }
    }
}

impl<N: Clone, E: Clone, S: Shape> Clone for LatticeGraph<N, E, S> {
    fn clone(&self) -> Self {
        let s = self.s.clone();
        // A panic while cloning leaks the edges cloned so far, but never drops an uninitialized one.
        let mut edges = uninit_slice::<E>(self.edges.len());
        for ((h, v, j), e) in self.valid_edges() {
            let i = Self::edge_index(&self.s, Offset::new(h, v), j);
            // SAFETY: the index comes from the same shaped storage.
            unsafe { edges.get_unchecked_mut(i) }.write(e.clone());
        }
        Self {
            nodes: self.nodes.clone(),
            edges,
            s,
        }
    }
}

impl<N: PartialEq, E: PartialEq, S: Shape + PartialEq> PartialEq for LatticeGraph<N, E, S> {
    fn eq(&self, other: &Self) -> bool {
        self.s == other.s
            && self.nodes == other.nodes
            && self
                .valid_edges()
                .zip(other.valid_edges())
                .all(|((_, a), (_, b))| a == b)
    }
}

impl<N: Eq, E: Eq, S: Shape + Eq> Eq for LatticeGraph<N, E, S> {}

impl<N: std::hash::Hash, E: std::hash::Hash, S: Shape + std::hash::Hash> std::hash::Hash
    for LatticeGraph<N, E, S>
{
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.s.hash(state);
        self.nodes.hash(state);
        for (_, e) in self.valid_edges() {
            e.hash(state);
        }
    }
}

impl<N: std::fmt::Debug, E: std::fmt::Debug, S: Shape + std::fmt::Debug> std::fmt::Debug
    for LatticeGraph<N, E, S>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        struct ValidEdges<'a, N, E, S: Shape>(&'a LatticeGraph<N, E, S>);
        impl<N, E: std::fmt::Debug, S: Shape> std::fmt::Debug for ValidEdges<'_, N, E, S> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_map().entries(self.0.valid_edges()).finish()
            }
        }
        f.debug_struct("LatticeGraph")
            .field("nodes", &self.nodes)
            .field("edges", &ValidEdges(self))
            .field("s", &self.s)
            .finish()
    }
}

impl<N, E, S> Default for LatticeGraph<N, E, S>
where
    N: Default,
    E: Default,
    S: Shape + Default + Clone,
{
    fn default() -> Self {
        Self::new(S::default())
    }
}

impl<N, E, S: Shape> GraphBase for LatticeGraph<N, E, S> {
    type NodeId = S::Coordinate;
    type EdgeId = (S::Coordinate, S::Axis);
}

impl<N, E, S: Shape> Data for LatticeGraph<N, E, S> {
    type NodeWeight = N;
    type EdgeWeight = E;
}

impl<N, E, S: Shape> DataMap for LatticeGraph<N, E, S> {
    #[inline(always)]
    fn node_weight(&self, id: Self::NodeId) -> Option<&Self::NodeWeight> {
        let offset = self.s.to_offset(id).ok()?;
        // SAFETY : offset must be checked in `to_offset`
        Some(unsafe { self.nodes.get_unchecked(Self::node_index(&self.s, offset)) })
    }

    #[inline(always)]
    fn edge_weight(&self, id: Self::EdgeId) -> Option<&Self::EdgeWeight> {
        let offset = self.s.to_offset(id.0).ok()?;
        let ax = id.1.to_index();

        // Must use the same check as the initialization of edges.
        if !Self::has_edge_at(&self.s, offset, ax) {
            return None;
        }
        // SAFETY : offset is checked in `to_offset`, and the edge slot is initialized when `has_edge_at` is true.
        unsafe {
            Some(
                self.edges
                    .get_unchecked(Self::edge_index(&self.s, offset, ax))
                    .assume_init_ref(),
            )
        }
    }
}

impl<N, E, S: Shape> DataMapMut for LatticeGraph<N, E, S> {
    fn node_weight_mut(&mut self, id: Self::NodeId) -> Option<&mut Self::NodeWeight> {
        let offset = self.s.to_offset(id).ok()?;

        // SAFETY : offset must be checked in `to_offset`
        unsafe { Some(self.nodes.get_unchecked_mut(Self::node_index(&self.s, offset))) }
    }

    fn edge_weight_mut(&mut self, id: Self::EdgeId) -> Option<&mut Self::EdgeWeight> {
        let offset = self.s.to_offset(id.0).ok()?;
        let ax = id.1.to_index();
        // Must use the same check as the initialization of edges.
        if !Self::has_edge_at(&self.s, offset, ax) {
            return None;
        }
        unsafe {
            Some(
                self.edges
                    .get_unchecked_mut(Self::edge_index(&self.s, offset, ax))
                    .assume_init_mut(),
            )
        }
    }
}

impl<N, E, S: Shape> LatticeGraph<N, E, S> {
    #[doc(hidden)]
    #[inline]
    pub unsafe fn node_weight_unchecked(
        &self,
        id: <LatticeGraph<N, E, S> as GraphBase>::NodeId,
    ) -> &<LatticeGraph<N, E, S> as Data>::NodeWeight {
        let offset = self.s.to_offset_unchecked(id);
        // SAFETY : offset must be checked in `to_offset`
        self.node_weight_unchecked_raw(offset)
    }

    #[doc(hidden)]
    #[inline]
    pub unsafe fn node_weight_unchecked_raw(
        &self,
        offset: Offset,
    ) -> &<LatticeGraph<N, E, S> as Data>::NodeWeight {
        self.nodes.get_unchecked(Self::node_index(&self.s, offset))
    }

    #[doc(hidden)]
    #[inline]
    pub unsafe fn edge_weight_unchecked(
        &self,
        id: <LatticeGraph<N, E, S> as GraphBase>::EdgeId,
    ) -> &<LatticeGraph<N, E, S> as Data>::EdgeWeight {
        let offset = self.s.to_offset_unchecked(id.0);
        let ax = id.1.to_index();
        self.edge_weight_unchecked_raw((offset, ax))
    }

    #[doc(hidden)]
    #[inline]
    pub unsafe fn edge_weight_unchecked_raw(
        &self,
        (offset, ax): (Offset, usize),
    ) -> &<LatticeGraph<N, E, S> as Data>::EdgeWeight {
        self.edges
            .get_unchecked(Self::edge_index(&self.s, offset, ax))
            .assume_init_ref()
    }

    #[doc(hidden)]
    #[inline]
    pub unsafe fn neighbor_node_weight_unchecked_raw(
        &self,
        source_offset: Offset,
        dir: &<S::Axis as Axis>::Direction,
    ) -> Option<(&N, Offset)> {
        // Try to move to neighbor offset directly
        if let Ok(target_offset) = self.s.move_offset(source_offset, dir) {
            let node_ref = self
                .nodes
                .get_unchecked(Self::node_index(&self.s, target_offset));
            Some((node_ref, target_offset))
        } else {
            None
        }
    }

    #[doc(hidden)]
    #[inline]
    pub unsafe fn node_weight_mut_unchecked(
        &mut self,
        id: <LatticeGraph<N, E, S> as GraphBase>::NodeId,
    ) -> &mut <LatticeGraph<N, E, S> as Data>::NodeWeight {
        let offset = self.s.to_offset_unchecked(id);
        // SAFETY : offset must be checked in `to_offset`
        let i = Self::node_index(&self.s, offset);
        self.nodes.get_unchecked_mut(i)
    }

    #[doc(hidden)]
    #[inline]
    pub unsafe fn edge_weight_mut_unchecked(
        &mut self,
        id: <LatticeGraph<N, E, S> as GraphBase>::EdgeId,
    ) -> &mut <LatticeGraph<N, E, S> as Data>::EdgeWeight {
        let offset = self.s.to_offset_unchecked(id.0);
        let ax = id.1.to_index();
        let i = Self::edge_index(&self.s, offset, ax);
        self.edges.get_unchecked_mut(i).assume_init_mut()
    }
}

///Wrapper for [`Axis`] to be [`EdgeType`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdgeTypeWrap<A>(PhantomData<A>);
impl<A: Axis> EdgeType for EdgeTypeWrap<A> {
    #[inline]
    fn is_directed() -> bool {
        A::DIRECTED
    }
}

impl<N, E, S: Shape> GraphProp for LatticeGraph<N, E, S> {
    type EdgeType = EdgeTypeWrap<S::Axis>;
}

/// Counts the edges by checking every edge slot, so it takes time proportional to
/// the node count times [`Axis::COUNT`].
impl<N, E, S: Shape> EdgeCount for LatticeGraph<N, E, S> {
    fn edge_count(&self) -> usize {
        let s = &self.s;
        let (h, v) = (s.horizontal(), s.vertical());
        (0..h)
            .flat_map(|oh| (0..v).map(move |ov| Offset::new(oh, ov)))
            .map(|o| {
                (0..S::Axis::COUNT)
                    .filter(|&j| Self::has_edge_at(s, o, j))
                    .count()
            })
            .sum()
    }
}

/// The index of an edge is its slot in the edge storage: `node * Axis::COUNT + axis`,
/// where `node` is the row-major index of the node that holds the edge.
///
/// The indices are not compact. Slots at the border of a shape hold no edge but still have
/// an index, so [`edge_bound`](EdgeIndexable::edge_bound) can be larger than
/// [`edge_count`](EdgeCount::edge_count), and [`from_index`](EdgeIndexable::from_index)
/// of such a slot returns an id without an edge ([`edge_weight`](DataMap::edge_weight) returns `None`).
impl<N, E, S: Shape> EdgeIndexable for LatticeGraph<N, E, S> {
    #[inline]
    fn edge_bound(&self) -> usize {
        self.edges.len()
    }

    /// # Panics
    ///
    /// Panics if the node of the edge is outside of the graph.
    #[inline]
    fn to_index(&self, (node, axis): Self::EdgeId) -> usize {
        let offset = self
            .s
            .to_offset(node)
            .unwrap_or_else(|_| panic!("the node of the edge is outside of the graph"));
        Self::edge_index(&self.s, offset, axis.to_index())
    }

    /// # Panics
    ///
    /// Panics if `i` is not less than [`edge_bound`](EdgeIndexable::edge_bound).
    #[inline]
    fn from_index(&self, i: usize) -> Self::EdgeId {
        assert!(i < self.edges.len(), "edge index {} is out of bounds", i);
        let (offset, axis) = Self::edge_slot(&self.s, i);
        let axis = <S::Axis as Axis>::from_index(axis).expect("axis index is less than `Axis::COUNT`");
        (self.s.offset_to_coordinate(offset), axis)
    }
}

/// [`VisitMap`] of [`LatticeGraph`].
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct VisMap<S> {
    v: FixedBitSet,
    s: S,
}

impl<S: Shape> VisMap<S> {
    pub(crate) fn new(s: S) -> Self {
        // Indexed by `Shape::offset_to_index`, the same order as the node storage.
        let v = FixedBitSet::with_capacity(s.node_count());
        Self { v, s }
    }

    #[inline(always)]
    fn index(&self, a: S::Coordinate) -> Option<usize> {
        let offset = self.s.to_offset(a).ok()?;
        Some(self.s.offset_to_index(offset))
    }
}

impl<S: Shape> VisitMap<S::Coordinate> for VisMap<S> {
    #[inline]
    fn visit(&mut self, a: S::Coordinate) -> bool {
        match self.index(a) {
            Some(i) => !self.v.put(i),
            None => false,
        }
    }

    #[inline]
    fn is_visited(&self, a: &S::Coordinate) -> bool {
        match self.index(*a) {
            Some(i) => self.v.contains(i),
            None => false,
        }
    }

    #[inline]
    fn unvisit(&mut self, a: S::Coordinate) -> bool {
        match self.index(a) {
            Some(i) => {
                let prev = self.v.contains(i);
                self.v.set(i, false);
                prev
            }
            None => false,
        }
    }
}

impl<N, E, S: Shape + Clone> Visitable for LatticeGraph<N, E, S> {
    type Map = VisMap<S>;

    fn visit_map(&self) -> Self::Map {
        VisMap::new(self.s.clone())
    }

    fn reset_map(&self, map: &mut Self::Map) {
        map.s = self.s.clone();
        map.v.clear();
        map.v.grow(self.s.node_count());
    }
}
