# Changelog

## Unreleased

### Added

- `LatticeGraph` implements `petgraph::visit::EdgeCount` and `EdgeIndexable`.
  The edge indices are not compact: `edge_bound()` can be larger than `edge_count()`.
  With both `NodeIndexable` and `EdgeIndexable` in scope (e.g. `use petgraph::visit::*`),
  `graph.to_index(..)` and `graph.from_index(..)` are ambiguous;
  call them as `NodeIndexable::to_index(&graph, ..)` instead.
  `petgraph::algo::ford_fulkerson` works with `LatticeGraph` now.
  `dinics` of petgraph 0.8.3 panics on it, because it sizes its buffer by `edge_count()` (fixed in petgraph#1034, not released yet).
- `hex::double_coord` supports `EvenR`, `OddQ` and `EvenQ` in addition to `OddR`.
  The coordinate is doubled horizontally for the R shapes and vertically for the Q shapes.
  For the even shapes, the valid coordinates are the ones where `h + v` is odd.
- `hex::mirror`: hex graphs whose left and right sides (`MirrorR`) or top and bottom sides (`MirrorQ`)
  are mirrored. The rows (or columns) alternate between short and long ones,
  and their number must be even. The coordinate is `DoubleCoord`.

### Changed

- The square graphs moved from `lattice_abstract::square` to `square`
  (e.g. `lattice_graph::square::UndirectedSquareGraph`).
  `lattice_abstract::square` still re-exports them, but is deprecated and will be removed in a future version.

## 0.8.0

### Breaking changes

- `lattice_abstract::shapes::Shape` is now an `unsafe trait`.
  `LatticeGraph` reads its storage without bounds checks based on what `Shape` returns,
  so an implementation must follow the rules in the `# Safety` section of `Shape`.
  Write your implementation as `unsafe impl` and test it with the new `shapes::check_shape`.
- The deprecated `square` module (`SquareGraph`) is removed.
  Use `lattice_abstract::square::UndirectedSquareGraph` instead.
  The loops are available as `SquareShape<_, LoopX | LoopY | LoopXY>` (see below).
  `SquareGraph`'s index type parameter `Ix` has no equivalent; nodes are `SquareOffset`.

  | 0.7 | 0.8 |
  |---|---|
  | `SquareGraph<N, E>` | `UndirectedSquareGraph<N, E>` |
  | `SquareGraph<N, E, Ix, HVLoop>` | `UndirectedSquareGraph<N, E, LoopXY>` |
  | `HorizontalLoop` / `VerticalLoop` | `LoopX` / `LoopY` |

- Changes to `Axis` and `AxisDirection` for custom shapes:
  - `Axis::foward` is renamed to `Axis::forward`.
  - `AxisDirection` requires `Debug`.
  - The deprecated `AxisDirection::is_forward` / `is_backward` are removed. Use `Axis::is_forward_direction`.
  - `AxisDirection::init` and `next_direction` are added, with default implementations based on `dir_from_index`.
  - `Axis::reverse_direction` and `Axis::next_direction` are added, with default implementations.
- Other deprecated items are removed:
  `SquareGraphAbstractx` (use `UndirectedSquareGraph`), `Shape::horizontal_edge_size` / `vertical_edge_size`,
  `lattice_abstract::shapes::Direction<T>`, `hex::shapes::LEW` (use `LoopEW`).
- The ndarray dependency is removed, and so are its re-exports from the crate root
  (`Array2`, `ArrayView2`, `ArrayViewMut2`).
  `LatticeGraph` stores the weights in its own row-major storage.
  The hidden `LatticeGraph::new_raw` takes row-major `Vec`s instead of ndarray arrays,
  and is now a safe function that panics on a length mismatch.
- Dependencies: const-generic-wrap 0.3 → 1.0 (`WrapUSIZE` appears in the `Const*` type aliases), petgraph 0.8.3, fixedbitset 0.5.7, hex2d 1.1.
- MSRV is Rust 1.81. The crate uses the 2021 edition.
- These inputs used to be undefined behavior in release builds and now panic:
  a `hex2d::Coordinate` value that doesn't fit in its integer type,
  an inconsistent user `Shape`,
  a flat-top hex graph looped in E-W direction with an odd width.

### Added

- Loops for square graphs: `SquareShape<E, L>` takes `L = ()` (no loop), `LoopX`, `LoopY` or `LoopXY`.
  `UndirectedSquareGraph` and `DirectedSquareGraph` take `L` as the third type parameter.
- `shapes::check_shape` and `ShapeCheckError`, to check a `Shape` implementation in tests.
- `Shape::validate`, called once when a graph is created. It has a default no-op implementation.

### Fixed

- Undefined behavior reachable from safe APIs:
  `edges()` on a coordinate outside the graph,
  `edge_weight` on an edge slot that is not initialized with an inconsistent `Shape`,
  the conversion of `hex2d::Coordinate`,
  and an unchecked round trip through the coordinate type in `edges()`.
- The crate didn't compile with `default-features = false`, or with only `hex2d`.
- `neighbors`, `is_adjacent`, `is_neighbor` and `get_direction` returned results for coordinates outside the graph.
- `neighbors_directed(_, Incoming)` returned the outgoing neighbors on directed lattices.
- `DoubleCoordShape` accepted a coordinate whose `h` and `v` have different parity as an alias of another node.
  Such a coordinate is now outside the graph.
