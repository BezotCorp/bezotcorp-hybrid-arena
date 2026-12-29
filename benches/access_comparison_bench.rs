use std::hint::black_box;
use std::time::Duration;

use criterion::{
    BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
};
use generational_arena::Arena;
use hybrid_arena::{BumpArena, SlotArena};
use slab::Slab;
use slotmap::{DenseSlotMap, SlotMap};
use thunderdome::Arena as Thunderdome;

const SIZES: [usize; 5] = [
    1_000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
];

fn shuffle<T>(values: &mut [T]) {
    let mut state = 0x9E3779B97F4A7C15_u64;

    for index in (1..values.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;

        values.swap(index, (state % (index as u64 + 1)) as usize);
    }
}

fn access_comparison(c: &mut Criterion) {
    for size in SIZES {
        for order in ["sequential", "random"] {
            let mut group = c.benchmark_group(
                format!("access_comparison/{order}")
            );

            group.sample_size(20);
            group.warm_up_time(Duration::from_secs(1));
            group.measurement_time(Duration::from_secs(3));
            group.throughput(Throughput::Elements(size as u64));

            macro_rules! read_bench {
                ($name:literal, $ids:expr, $access:expr) => {
                    group.bench_function(
                        BenchmarkId::new($name, size),
                        |b| {
                            b.iter(|| {
                                let mut sum = 0_u64;

                                for &id in black_box($ids) {
                                    let value: &u64 = ($access)(id);
                                    sum = sum.wrapping_add(*value);
                                }

                                black_box(sum)
                            });
                        },
                    );
                };
            }

            macro_rules! arena_bench {
                ($name:literal, $arena:expr, $insert:ident) => {
                    group.bench_function(
                        BenchmarkId::new($name, size),
                        |b| {
                            let mut arena = $arena;

                            let mut ids: Vec<_> = (0..size)
                                .map(|value| arena.$insert(value as u64))
                                .collect();

                            if order == "random" {
                                shuffle(&mut ids);
                            }

                            b.iter(|| {
                                let mut sum = 0_u64;

                                for &id in black_box(&ids) {
                                    sum = sum.wrapping_add(
                                        *arena.get(id).unwrap()
                                    );
                                }

                                black_box(sum)
                            });
                        },
                    );
                };
            }

            {
                let mut arena = BumpArena::with_capacity(size);

                let mut ids: Vec<_> = (0..size)
                    .map(|value| arena.alloc(value as u64).unwrap())
                    .collect();

                if order == "random" {
                    shuffle(&mut ids);
                }

                read_bench!(
                    "hybrid_bump/get",
                    &ids,
                    |id| arena.get(id).unwrap()
                );

                read_bench!(
                    "hybrid_bump/get_safe",
                    &ids,
                    |id| arena.get_safe(id).unwrap()
                );

                read_bench!(
                    "hybrid_bump/index",
                    &ids,
                    |id| &arena[id]
                );
            }

            {
                let mut arena = SlotArena::with_capacity(size);

                let mut ids: Vec<_> = (0..size)
                    .map(|value| arena.alloc(value as u64).unwrap())
                    .collect();

                if order == "random" {
                    shuffle(&mut ids);
                }

                read_bench!(
                    "hybrid_slot/get",
                    &ids,
                    |id| arena.get(id).unwrap()
                );

                read_bench!(
                    "hybrid_slot/index",
                    &ids,
                    |id| &arena[id]
                );
            }

            {
                let values: Vec<u64> =
                    (0..size as u64).collect();

                let mut ids: Vec<usize> =
                    (0..size).collect();

                if order == "random" {
                    shuffle(&mut ids);
                }

                read_bench!(
                    "vec/get",
                    &ids,
                    |id| values.get(id).unwrap()
                );

                read_bench!(
                    "vec/index",
                    &ids,
                    |id| &values[id]
                );
            }

            arena_bench!(
                "slotmap/get",
                SlotMap::with_capacity(size),
                insert
            );

            arena_bench!(
                "dense_slotmap/get",
                DenseSlotMap::with_capacity(size),
                insert
            );

            arena_bench!(
                "thunderdome/get",
                Thunderdome::with_capacity(size),
                insert
            );

            arena_bench!(
                "generational_arena/get",
                Arena::with_capacity(size),
                insert
            );

            arena_bench!(
                "slab/get",
                Slab::with_capacity(size),
                insert
            );

            group.finish();
        }
    }
}

criterion_group!(benches, access_comparison);
criterion_main!(benches);
