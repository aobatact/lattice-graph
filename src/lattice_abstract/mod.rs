//! Module for Abstract 2D Lattice Graph. It is used inside by other lattice graph in other modules like [`hex`](`crate::hex`).
//! Use it when you want to define your own lattice graph, or to use the concreate visit iterator structs for traits in [`visit`](`petgraph::visit`).

use crate::unreachable_debug_checked;
use fixedbitset::FixedBitSet;
use ndarray::{Array2, Array3};
use petgraph::{
    data::{DataMap, DataMapMut},
    visit::{Data, GraphBase, GraphProp, NodeCount, VisitMap, Visitable},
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
pub mod square;

/// Abstract Lattice Graph.
/// It holds the node and edge weight data.
/// The actural behaviour is dependent on [`Shape`](`shapes::Shape`).
pub struct LatticeGraph<N, E, S: Shape> {
    /// Node weights indexed by `(horizontal, vertical)`. Always in standard (row-major) layout.
    nodes: Array2<N>,
    /// Edge weights indexed by `(horizontal, vertical, axis)`.
    /// Only the slots whose edge exists (see [`Self::has_edge_at`]) are initialized.
    edges: Array3<MaybeUninit<E>>,
    s: S,
}

impl<N, E, S: Shape> LatticeGraph<N, E, S> {
    /// Creates a graph from raw data. This api might change.
    /// Edge weights in the slots where no edge exists are dropped.
    ///
    /// # Safety
    ///
    /// `nodes` must have the shape `(s.horizontal(), s.vertical())` and
    /// `edges` must have the shape `(s.horizontal(), s.vertical(), S::Axis::COUNT)`.
    #[doc(hidden)]
    pub unsafe fn new_raw(nodes: Array2<N>, edges: Array3<E>, s: S) -> Self {
        let dim = (s.horizontal(), s.vertical(), S::Axis::COUNT);
        assert_eq!(nodes.dim(), (dim.0, dim.1));
        assert_eq!(edges.dim(), dim);
        // Keep the node storage in standard (row-major) layout. Some iterators rely on it.
        let nodes = if nodes.is_standard_layout() {
            nodes
        } else {
            let v: Vec<N> = nodes.into_iter().collect();
            Array2::from_shape_vec((dim.0, dim.1), v).unwrap_unchecked()
        };
        let edges: Vec<MaybeUninit<E>> = edges.into_iter().map(MaybeUninit::new).collect();
        let mut edges = Array3::from_shape_vec(dim, edges).unwrap_unchecked();
        if std::mem::needs_drop::<E>() {
            for ((h, v, j), e) in edges.indexed_iter_mut() {
                if !Self::has_edge_at(&s, Offset::new(h, v), j) {
                    e.assume_init_drop();
                }
            }
        }
        Self { nodes, edges, s }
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
        self.edges
            .indexed_iter()
            .filter(move |((h, v, j), _)| Self::has_edge_at(s, Offset::new(*h, *v), *j))
            // SAFETY: the slot is valid, so it is initialized.
            .map(|(i, e)| (i, unsafe { e.assume_init_ref() }))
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
        let nodes = Array2::uninit((s.horizontal(), s.vertical()));
        let ac = S::Axis::COUNT;
        let edges = Array3::<MaybeUninit<E>>::uninit((s.horizontal(), s.vertical(), ac));
        LatticeGraph { nodes, edges, s }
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
                unsafe { nodes.uget_mut((h, v)) }.write(n(c));
                for j in 0..S::Axis::COUNT {
                    if !Self::has_edge_at(s, offset, j) {
                        continue;
                    }
                    let a = unsafe { <S::Axis as Axis>::from_index_unchecked(j) };
                    let ex = e(c, a);
                    // SAFETY: (h, v, j) is in bounds.
                    unsafe { edges.uget_mut((h, v, j)) }.write(MaybeUninit::new(ex));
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
    let mut hex = unsafe { HexGraphConst::<f32, (), OddR, 5, 5>::new_uninit_s() };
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
            nodes: core::ptr::read(&md.nodes).assume_init(),
            // `MaybeUninit<MaybeUninit<E>>` -> `MaybeUninit<E>`, which is always valid.
            edges: core::ptr::read(&md.edges).assume_init(),
            s: core::ptr::read(&md.s),
        }
    }
}

impl<N, E, S: Shape> Drop for LatticeGraph<N, E, S> {
    fn drop(&mut self) {
        // Edge storage is `MaybeUninit`, so drop only the valid (initialized) edges here.
        if std::mem::needs_drop::<E>() {
            let s = &self.s;
            for ((h, v, j), e) in self.edges.indexed_iter_mut() {
                if Self::has_edge_at(s, Offset::new(h, v), j) {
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
        let mut edges = Array3::<E>::uninit(self.edges.raw_dim());
        for ((h, v, j), e) in self.valid_edges() {
            // SAFETY: (h, v, j) is in bounds as it comes from the same shaped array.
            unsafe { edges.uget_mut((h, v, j)) }.write(e.clone());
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
        Some(unsafe { self.nodes.uget((offset.horizontal, offset.vertical)) })
    }

    #[inline(always)]
    fn edge_weight(&self, id: Self::EdgeId) -> Option<&Self::EdgeWeight> {
        let offset = self.s.to_offset(id.0).ok()?;
        let ax = id.1.to_index();

        if self.s.move_coord(id.0, id.1.forward()).is_err() {
            return None;
        }
        // SAFETY : offset must be checked in `to_offset` and `move_coord`
        unsafe {
            Some(
                self.edges
                    .uget((offset.horizontal, offset.vertical, ax))
                    .assume_init_ref(),
            )
        }
    }
}

impl<N, E, S: Shape> DataMapMut for LatticeGraph<N, E, S> {
    fn node_weight_mut(&mut self, id: Self::NodeId) -> Option<&mut Self::NodeWeight> {
        let offset = self.s.to_offset(id).ok()?;

        // SAFETY : offset must be checked in `to_offset`
        unsafe { Some(self.nodes.uget_mut((offset.horizontal, offset.vertical))) }
    }

    fn edge_weight_mut(&mut self, id: Self::EdgeId) -> Option<&mut Self::EdgeWeight> {
        let offset = self.s.to_offset(id.0).ok()?;
        let ax = id.1.to_index();
        if self.s.move_coord(id.0, id.1.forward()).is_err() {
            return None;
        }
        unsafe {
            Some(
                self.edges
                    .uget_mut((offset.horizontal, offset.vertical, ax))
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
        self.nodes
            .uget((offset.horizontal, offset.vertical))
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
            .uget((offset.horizontal, offset.vertical, ax))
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
                .uget((target_offset.horizontal, target_offset.vertical));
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
        self.nodes
            .uget_mut((offset.horizontal, offset.vertical))
    }

    #[doc(hidden)]
    #[inline]
    pub unsafe fn edge_weight_mut_unchecked(
        &mut self,
        id: <LatticeGraph<N, E, S> as GraphBase>::EdgeId,
    ) -> &mut <LatticeGraph<N, E, S> as Data>::EdgeWeight {
        let offset = self.s.to_offset_unchecked(id.0);
        let ax = id.1.to_index();
        self.edges
            .uget_mut((offset.horizontal, offset.vertical, ax))
            .assume_init_mut()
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

/// [`VisitMap`] of [`LatticeGraph`].
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct VisMap<S> {
    v: Vec<FixedBitSet>,
    s: S,
}

impl<S: Shape> VisMap<S> {
    pub(crate) fn new(s: S) -> Self {
        let h = s.horizontal();
        let v = s.vertical();
        // Row-major: outer vector for vertical (rows), inner FixedBitSet for horizontal (columns)
        let vec = (0..v).map(|_| FixedBitSet::with_capacity(h)).collect();
        Self { v: vec, s }
    }
}

impl<S: Shape> VisitMap<S::Coordinate> for VisMap<S> {
    fn visit(&mut self, a: S::Coordinate) -> bool {
        self.s
            .to_offset(a)
            .ok()
            .and_then(|offset| {
                // Row-major: v[vertical][horizontal]
                self.v
                    .get_mut(offset.vertical)
                    .map(|bitset| !bitset.put(offset.horizontal))
            })
            .unwrap_or(false)
    }

    fn is_visited(&self, a: &S::Coordinate) -> bool {
        self.s
            .to_offset(*a)
            .ok()
            .and_then(|offset| {
                // Row-major: v[vertical][horizontal]
                self.v
                    .get(offset.vertical)
                    .map(|bitset| bitset.contains(offset.horizontal))
            })
            .unwrap_or(false)
    }

    fn unvisit(&mut self, a: S::Coordinate) -> bool {
        self.s
            .to_offset(a)
            .ok()
            .and_then(|offset| {
                // Row-major: v[vertical][horizontal]
                self.v.get_mut(offset.vertical).map(|bitset| {
                    bitset.set(offset.horizontal, false);
                    true
                })
            })
            .unwrap_or(false)
    }
}

impl<N, E, S: Shape + Clone> Visitable for LatticeGraph<N, E, S> {
    type Map = VisMap<S>;

    fn visit_map(&self) -> Self::Map {
        VisMap::new(self.s.clone())
    }

    fn reset_map(&self, map: &mut Self::Map) {
        map.v.iter_mut().for_each(|x| x.clear())
    }
}
