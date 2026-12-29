use bumpalo::Bump;
use criterion::{
    BatchSize, BenchmarkId, Criterion, Throughput,
    criterion_group, criterion_main,
};
use generational_arena::Arena;
use hybrid_arena::{BumpArena, SlotArena};
use slab::Slab;
use slotmap::{DenseSlotMap, SlotMap};
use std::hint::black_box;
use typed_arena::Arena as TypedArena;

const SIZES: [usize; 3] = [1_000, 10_000, 100_000];

fn bump_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("comparison/bump/allocation");

    for size in SIZES {
        group.throughput(Throughput::Elements(size as u64));

        group.bench_function(BenchmarkId::new("hybrid_arena", size), |b| {
            b.iter(|| {
                let mut arena = BumpArena::with_capacity(size);
                for i in 0..size {
                    black_box(arena.alloc(i as u64).unwrap());
                }
                black_box(arena)
            });
        });

        group.bench_function(BenchmarkId::new("vec", size), |b| {
            b.iter(|| {
                let mut values = Vec::with_capacity(size);
                for i in 0..size {
                    let index = values.len();
                    values.push(i as u64);
                    black_box(index);
                }
                black_box(values)
            });
        });

        group.bench_function(BenchmarkId::new("bumpalo", size), |b| {
            b.iter(|| {
                let arena = Bump::with_capacity(
                    size * std::mem::size_of::<u64>(),
                );
                for i in 0..size {
                    black_box(arena.alloc(i as u64));
                }
                black_box(arena)
            });
        });

        group.bench_function(BenchmarkId::new("typed_arena", size), |b| {
            b.iter(|| {
                let arena = TypedArena::with_capacity(size);
                for i in 0..size {
                    black_box(arena.alloc(i as u64));
                }
                black_box(arena)
            });
        });
    }

    group.finish();
}

macro_rules! slot_suite {
    ($c:expr, $name:literal, $create:expr, $insert:expr,
     $get:expr, $remove:expr, $iter:expr) => {{
        let mut group = $c.benchmark_group(
            concat!("comparison/slot/", $name),
        );

        for size in SIZES {
            group.throughput(Throughput::Elements(size as u64));

            group.bench_function(
                BenchmarkId::new("allocation", size),
                |b| {
                    b.iter(|| {
                        let mut arena = ($create)(size);
                        for i in 0..size {
                            black_box(($insert)(&mut arena, i as u64));
                        }
                        black_box(arena)
                    });
                },
            );

            let mut arena = ($create)(size);
            let ids: Vec<_> = (0..size)
                .map(|i| ($insert)(&mut arena, i as u64))
                .collect();

            group.bench_function(
                BenchmarkId::new("get", size),
                |b| {
                    b.iter(|| {
                        let mut sum = 0u64;
                        for id in &ids {
                            sum = sum.wrapping_add(
                                ($get)(&arena, *id),
                            );
                        }
                        black_box(sum)
                    });
                },
            );

            group.bench_function(
                BenchmarkId::new("iteration", size),
                |b| {
                    b.iter(|| black_box(($iter)(&arena)));
                },
            );

            group.throughput(Throughput::Elements(size as u64 * 2));

            group.bench_function(
                BenchmarkId::new("remove_realloc", size),
                |b| {
                    b.iter_batched(
                        || {
                            let mut arena = ($create)(size);
                            let ids: Vec<_> = (0..size)
                                .map(|i| ($insert)(&mut arena, i as u64))
                                .collect();
                            (arena, ids)
                        },
                        |(mut arena, ids)| {
                            for id in ids {
                                black_box(($remove)(&mut arena, id));
                            }
                            for i in 0..size {
                                black_box(($insert)(&mut arena, i as u64));
                            }
                            black_box(arena)
                        },
                        BatchSize::PerIteration,
                    );
                },
            );
        }

        group.finish();
    }};
}

fn slot_comparison(c: &mut Criterion) {
    slot_suite!(
        c,
        "hybrid_arena",
        SlotArena::<u64>::with_capacity,
        |a: &mut SlotArena<u64>, v| a.alloc(v).unwrap(),
        |a: &SlotArena<u64>, id| *a.get(id).unwrap(),
        |a: &mut SlotArena<u64>, id| a.remove(id).unwrap(),
        |a: &SlotArena<u64>| a.iter().copied().sum::<u64>()
    );

    slot_suite!(
        c,
        "slotmap",
        SlotMap::<slotmap::DefaultKey, u64>::with_capacity,
        |a: &mut SlotMap<slotmap::DefaultKey, u64>, v| a.insert(v),
        |a: &SlotMap<slotmap::DefaultKey, u64>, id| *a.get(id).unwrap(),
        |a: &mut SlotMap<slotmap::DefaultKey, u64>, id| a.remove(id).unwrap(),
        |a: &SlotMap<slotmap::DefaultKey, u64>| a.values().copied().sum::<u64>()
    );

    slot_suite!(
        c,
        "dense_slotmap",
        DenseSlotMap::<slotmap::DefaultKey, u64>::with_capacity,
        |a: &mut DenseSlotMap<slotmap::DefaultKey, u64>, v| a.insert(v),
        |a: &DenseSlotMap<slotmap::DefaultKey, u64>, id| *a.get(id).unwrap(),
        |a: &mut DenseSlotMap<slotmap::DefaultKey, u64>, id| a.remove(id).unwrap(),
        |a: &DenseSlotMap<slotmap::DefaultKey, u64>| a.values().copied().sum::<u64>()
    );

    slot_suite!(
        c,
        "thunderdome",
        thunderdome::Arena::<u64>::with_capacity,
        |a: &mut thunderdome::Arena<u64>, v| a.insert(v),
        |a: &thunderdome::Arena<u64>, id| *a.get(id).unwrap(),
        |a: &mut thunderdome::Arena<u64>, id| a.remove(id).unwrap(),
        |a: &thunderdome::Arena<u64>| a.iter().map(|(_, v)| *v).sum::<u64>()
    );

    slot_suite!(
        c,
        "generational_arena",
        Arena::<u64>::with_capacity,
        |a: &mut Arena<u64>, v| a.insert(v),
        |a: &Arena<u64>, id| *a.get(id).unwrap(),
        |a: &mut Arena<u64>, id| a.remove(id).unwrap(),
        |a: &Arena<u64>| a.iter().map(|(_, v)| *v).sum::<u64>()
    );

    slot_suite!(
        c,
        "slab",
        Slab::<u64>::with_capacity,
        |a: &mut Slab<u64>, v| a.insert(v),
        |a: &Slab<u64>, id| *a.get(id).unwrap(),
        |a: &mut Slab<u64>, id| a.remove(id),
        |a: &Slab<u64>| a.iter().map(|(_, v)| *v).sum::<u64>()
    );
}

criterion_group!(benches, bump_allocation, slot_comparison);
criterion_main!(benches);
