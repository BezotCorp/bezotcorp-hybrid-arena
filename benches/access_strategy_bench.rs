use std::hint::black_box;

use criterion::{
    BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
};
use hybrid_arena::{BumpArena, SlotArena};

const SIZES: [usize; 3] = [1_000, 10_000, 100_000];

fn shuffle<T>(values: &mut [T]) {
    let mut state = 0x9E3779B97F4A7C15_u64;

    for index in (1..values.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;

        values.swap(index, (state % (index as u64 + 1)) as usize);
    }
}

fn access_strategies(c: &mut Criterion) {
    for size in SIZES {
        let mut bump = BumpArena::with_capacity(size);
        let mut slot = SlotArena::with_capacity(size);

        let bump_ids: Vec<_> = (0..size)
            .map(|value| bump.alloc(value as u64).unwrap())
            .collect();

        let slot_ids: Vec<_> = (0..size)
            .map(|value| slot.alloc(value as u64).unwrap())
            .collect();

        for order in ["sequential", "random"] {
            let mut bump_ids = bump_ids.clone();
            let mut slot_ids = slot_ids.clone();

            if order == "random" {
                shuffle(&mut bump_ids);
                shuffle(&mut slot_ids);
            }

            let mut group = c.benchmark_group(
                format!("strategy/{order}")
            );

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

            read_bench!(
                "bump/get",
                &bump_ids,
                |id| bump.get(id).unwrap()
            );

            read_bench!(
                "bump/get_safe",
                &bump_ids,
                |id| bump.get_safe(id).unwrap()
            );

            read_bench!(
                "bump/index",
                &bump_ids,
                |id| &bump[id]
            );

            read_bench!(
                "slot/get",
                &slot_ids,
                |id| slot.get(id).unwrap()
            );

            read_bench!(
                "slot/index",
                &slot_ids,
                |id| &slot[id]
            );

            group.bench_function(
                BenchmarkId::new("bump/get_mut", size),
                |b| {
                    b.iter(|| {
                        for &id in black_box(&bump_ids) {
                            let value = bump.get_mut(id).unwrap();
                            *value = black_box(*value).wrapping_add(1);
                        }
                    });
                },
            );

            group.bench_function(
                BenchmarkId::new("bump/get_safe_mut", size),
                |b| {
                    b.iter(|| {
                        for &id in black_box(&bump_ids) {
                            let value = bump.get_safe_mut(id).unwrap();
                            *value = black_box(*value).wrapping_add(1);
                        }
                    });
                },
            );

            group.bench_function(
                BenchmarkId::new("bump/index_mut", size),
                |b| {
                    b.iter(|| {
                        for &id in black_box(&bump_ids) {
                            let value = &mut bump[id];
                            *value = black_box(*value).wrapping_add(1);
                        }
                    });
                },
            );

            group.finish();
        }
    }
}

criterion_group!(benches, access_strategies);
criterion_main!(benches);
