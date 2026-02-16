use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use maglev::{ConsistentHasher, Maglev};
use uuid::Uuid;

fn make_nodes(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("node-{i}")).collect()
}

/// Benchmark construction while varying N (number of nodes) with fixed M (capacity).
fn bench_construction_vary_n(c: &mut Criterion) {
    let mut group = c.benchmark_group("construction_vary_N_fixed_M");
    let fixed_m: usize = 5003;

    for n in [5, 10, 20, 50, 100] {
        let nodes = make_nodes(n);
        group.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, _| {
            b.iter(|| Maglev::with_capacity(black_box(nodes.clone()), black_box(fixed_m)));
        });
    }
    group.finish();
}

/// Benchmark construction while varying M (capacity) with fixed N (number of nodes).
fn bench_construction_vary_m(c: &mut Criterion) {
    let mut group = c.benchmark_group("construction_vary_M_fixed_N");
    let fixed_n: usize = 10;
    let nodes = make_nodes(fixed_n);

    for m in [503, 1009, 5003, 10007, 20011] {
        group.bench_with_input(BenchmarkId::from_parameter(m), &m, |b, &m| {
            b.iter(|| Maglev::with_capacity(black_box(nodes.clone()), black_box(m)));
        });
    }
    group.finish();
}

/// Benchmark construction while scaling both N and M proportionally (M = N * 100)
/// to confirm overall O(N*M) = O(N^2 * 100) growth.
fn bench_construction_vary_both(c: &mut Criterion) {
    let mut group = c.benchmark_group("construction_vary_N_and_M");

    for n in [5, 10, 20, 50] {
        let nodes = make_nodes(n);
        let m = n * 100;
        let label = format!("N={n}_M={m}");
        group.bench_with_input(BenchmarkId::new("N*M", &label), &label, |b, _| {
            b.iter(|| Maglev::with_capacity(black_box(nodes.clone()), black_box(m)));
        });
    }
    group.finish();
}

/// Benchmark get() with varying M to show it remains O(1).
fn bench_get_vary_m(c: &mut Criterion) {
    let mut group = c.benchmark_group("get_vary_M");
    let fixed_n: usize = 10;
    let nodes = make_nodes(fixed_n);

    for m in [503, 1009, 5003, 10007, 20011] {
        let maglev = Maglev::with_capacity(nodes.clone(), m);
        group.bench_with_input(BenchmarkId::from_parameter(m), &m, |b, _| {
            b.iter(|| maglev.get(black_box("some-key")));
        });
    }
    group.finish();
}

/// Benchmark get() with varying N to show it remains O(1).
fn bench_get_vary_n(c: &mut Criterion) {
    let mut group = c.benchmark_group("get_vary_N");
    let fixed_m: usize = 5003;

    for n in [5, 10, 20, 50, 100] {
        let nodes = make_nodes(n);
        let maglev = Maglev::with_capacity(nodes, fixed_m);
        group.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, _| {
            b.iter(|| maglev.get(black_box("some-key")));
        });
    }
    group.finish();
}

/// Benchmark construction with 30 nodes and capacity 4000,
/// and get() lookup by a UUID v4 string.
fn bench_realistic_30_nodes_4000_cap(c: &mut Criterion) {
    let mut group = c.benchmark_group("realistic_N30_M4000");
    let nodes = make_nodes(30);
    let capacity = 4000;

    group.bench_function("construction", |b| {
        b.iter(|| Maglev::with_capacity(black_box(nodes.clone()), black_box(capacity)));
    });

    let maglev = Maglev::with_capacity(nodes, capacity);
    let uuid_key = Uuid::new_v4().to_string();

    group.bench_function("get_by_uuid", |b| {
        b.iter(|| maglev.get(black_box(uuid_key.as_str())));
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_construction_vary_n,
    bench_construction_vary_m,
    bench_construction_vary_both,
    bench_get_vary_m,
    bench_get_vary_n,
    bench_realistic_30_nodes_4000_cap,
);
criterion_main!(benches);
