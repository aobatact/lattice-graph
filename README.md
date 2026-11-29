# lattice-graph

[![Doc](https://docs.rs/lattice-graph/badge.svg)](https://docs.rs/lattice-graph) 
[![Crate](https://img.shields.io/crates/v/lattice-graph.svg)](https://crates.io/crates/lattice-graph)

Extension library for [petgraph](https://crates.io/crates/petgraph).
This adds a specialized graph for lattice (or grid) based graph structures for petgraph.
This provides a smaller and faster graph than the general purpose `petgraph::Graph` struct.
It can be used for path finding in tilemap based game.
This is for developing game, but it can be used for other purposes as well.

# Feature Status
- [x] Square grid graph.
  - [x] Loop support for square grid.
- [x] Hex grid graph.
  - [x] Mirrored hex grid (the left and right sides look the same).
- [ ] Hierarchical graph structure.
- [ ] (Virtual graph?)
- [ ] (Cubic graph?)

# MSRV
Rust 1.81 or later.

When building with an older toolchain than the latest dependencies need,
use a lock file resolved for the MSRV, e.g. Cargo 1.84 or later picks compatible versions
when `resolver.incompatible-rust-versions = "fallback"` is set (the default for the 2024 edition).
