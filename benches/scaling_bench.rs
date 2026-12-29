use criterion::{
    BenchmarkId, Criterion, Throughput,
    criterion_group, criterion_main,
};
use hybrid_arena::{BumpArena, SlotArena};
use std::hint::black_box;
use std::time::Duration;

fn scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("scaling");

    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));

    for size in [100_000usize, 1_000_000, 10_000_000] {
        group.throughput(Throughput::Elements(size as u64));

        group.bench_function(
            BenchmarkId::new("bump/allocation", size),
            |b| {
                b.iter(|| {
                    let mut arena = BumpArena::with_capacity(size);
                    for i in 0..size {
                        black_box(arena.alloc(i as u64).unwrap());
                    }
                    black_box(arena)
                });
            },
        );

        group.bench_function(
            BenchmarkId::new("slot/allocation", size),
            |b| {
                b.iter(|| {
                    let mut arena = SlotArena::with_capacity(size);
                    for i in 0..size {
                        black_box(arena.alloc(i as u64).unwrap());
                    }
                    black_box(arena)
                });
            },
        );

        group.bench_function(
            BenchmarkId::new("bump/iteration", size),
            |b| {
                let mut arena = BumpArena::with_capacity(size);
                for i in 0..size {
                    arena.alloc(i as u64).unwrap();
                }
                b.iter(|| black_box(arena.iter().sum::<u64>()));
            },
        );

        group.bench_function(
            BenchmarkId::new("slot/iteration", size),
            |b| {
                let mut arena = SlotArena::with_capacity(size);
                for i in 0..size {
                    arena.alloc(i as u64).unwrap();
                }
                b.iter(|| black_box(arena.iter().copied().sum::<u64>()));
            },
        );

        group.bench_function(
            BenchmarkId::new("bump/get", size),
            |b| {
                let mut arena = BumpArena::with_capacity(size);
                let ids: Vec<_> = (0..size)
                    .map(|i| arena.alloc(i as u64).unwrap())
                    .collect();

                b.iter(|| {
                    let mut sum = 0u64;
                    for id in &ids {
                        sum = sum.wrapping_add(*arena.get(*id).unwrap());
                    }
                    black_box(sum)
                });
            },
        );

        group.bench_function(
            BenchmarkId::new("slot/get", size),
            |b| {
                let mut arena = SlotArena::with_capacity(size);
                let ids: Vec<_> = (0..size)
                    .map(|i| arena.alloc(i as u64).unwrap())
                    .collect();

                b.iter(|| {
                    let mut sum = 0u64;
                    for id in &ids {
                        sum = sum.wrapping_add(*arena.get(*id).unwrap());
                    }
                    black_box(sum)
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, scaling);
criterion_main!(benches);
