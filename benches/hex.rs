use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use lattice_graph::hex::{axial_based, offset_based, shapes::OddR};
use lattice_graph::lattice_abstract::shapes::Axis;
use petgraph::algo::dijkstra;
use std::hint::black_box;
use petgraph::visit::*;

macro_rules! bench_shape {
    ($group:expr, $name:literal, $ty:ty, $n:expr) => {{
        let n = $n;
        let s = <$ty>::new(n, n);
        $group.bench_with_input(BenchmarkId::new(concat!($name, "/new_with"), n), &n, |b, _| {
            b.iter(|| {
                lattice_graph::lattice_abstract::LatticeGraph::<u32, u32, $ty>::new_with(
                    black_box(s.clone()),
                    |_| 1,
                    |_, _| 1,
                )
            })
        });
        let g = lattice_graph::lattice_abstract::LatticeGraph::<u32, u32, $ty>::new_with(
            s.clone(),
            |_| 1,
            |_, a| a.to_index() as u32 + 1,
        );
        $group.bench_with_input(BenchmarkId::new(concat!($name, "/edge_references"), n), &n, |b, _| {
            b.iter(|| black_box(&g).edge_references().map(|e| *e.weight()).sum::<u32>())
        });
        $group.bench_with_input(BenchmarkId::new(concat!($name, "/edges_all_nodes"), n), &n, |b, _| {
            b.iter(|| {
                let g = black_box(&g);
                g.node_identifiers()
                    .map(|x| g.edges(x).map(|e| *e.weight()).sum::<u32>())
                    .sum::<u32>()
            })
        });
        $group.bench_with_input(BenchmarkId::new(concat!($name, "/dijkstra"), n), &n, |b, _| {
            let start = g.node_identifiers().next().unwrap();
            b.iter(|| dijkstra(black_box(&g), start, None, |e| *e.weight()).len())
        });
    }};
}

fn hex(c: &mut Criterion) {
    let mut group = c.benchmark_group("hex");
    for n in [16usize, 64] {
        bench_shape!(group, "axial_oddr", axial_based::HexAxialShape<OddR, (), usize, usize>, n);
        bench_shape!(group, "offset_oddr", offset_based::HexOffsetShape<OddR, (), usize, usize>, n);
    }
    group.finish();
}

criterion_group!(benches, hex);
criterion_main!(benches);
