use criterion::{
    BenchmarkId, Criterion, Throughput,
    criterion_group, criterion_main,
};
use hybrid_arena::SlotArena;
use slotmap::{DenseSlotMap, SlotMap};
use std::hint::black_box;
use std::time::Duration;

macro_rules! fragmentation_suite {
    ($group:expr, $name:literal, $size:expr, $removed:expr,
     $create:expr, $insert:expr, $remove:expr,
     $get:expr, $iter:expr) => {{
        for operation in ["iteration", "get"] {
            $group.bench_function(
                BenchmarkId::new(
                    format!("{}/{}/removed_{}", $name, operation, $removed),
                    $size,
                ),
                |b| {
                    let mut arena = ($create)($size);
                    let mut ids = Vec::with_capacity($size);

                    for i in 0..$size {
                        let id = ($insert)(&mut arena, i as u64);

                        if i % 100 < $removed {
                            ids.push((id, true));
                        } else {
                            ids.push((id, false));
                        }
                    }

                    let mut active = Vec::new();

                    for (id, remove) in ids {
                        if remove {
                            black_box(($remove)(&mut arena, id));
                        } else {
                            active.push(id);
                        }
                    }

                    if operation == "iteration" {
                        b.iter(|| black_box(($iter)(&arena)));
                    } else {
                        b.iter(|| {
                            let mut sum = 0u64;
                            for id in &active {
                                sum = sum.wrapping_add(($get)(&arena, *id));
                            }
                            black_box(sum)
                        });
                    }
                },
            );
        }
    }};
}

fn fragmentation(c: &mut Criterion) {
    let mut group = c.benchmark_group("fragmentation");

    group.sample_size(20);
    group.measurement_time(Duration::from_secs(3));

    for size in [10_000usize, 100_000, 1_000_000] {
        for removed in [25usize, 50, 90] {
            let active = size * (100 - removed) / 100;
            group.throughput(Throughput::Elements(active as u64));

            fragmentation_suite!(
                group, "hybrid_arena", size, removed,
                SlotArena::<u64>::with_capacity,
                |a: &mut SlotArena<u64>, v| a.alloc(v).unwrap(),
                |a: &mut SlotArena<u64>, id| a.remove(id).unwrap(),
                |a: &SlotArena<u64>, id| *a.get(id).unwrap(),
                |a: &SlotArena<u64>| a.iter().copied().sum::<u64>()
            );

            fragmentation_suite!(
                group, "slotmap", size, removed,
                SlotMap::<slotmap::DefaultKey, u64>::with_capacity,
                |a: &mut SlotMap<slotmap::DefaultKey, u64>, v| a.insert(v),
                |a: &mut SlotMap<slotmap::DefaultKey, u64>, id| a.remove(id).unwrap(),
                |a: &SlotMap<slotmap::DefaultKey, u64>, id| *a.get(id).unwrap(),
                |a: &SlotMap<slotmap::DefaultKey, u64>| a.values().copied().sum::<u64>()
            );

            fragmentation_suite!(
                group, "dense_slotmap", size, removed,
                DenseSlotMap::<slotmap::DefaultKey, u64>::with_capacity,
                |a: &mut DenseSlotMap<slotmap::DefaultKey, u64>, v| a.insert(v),
                |a: &mut DenseSlotMap<slotmap::DefaultKey, u64>, id| a.remove(id).unwrap(),
                |a: &DenseSlotMap<slotmap::DefaultKey, u64>, id| *a.get(id).unwrap(),
                |a: &DenseSlotMap<slotmap::DefaultKey, u64>| a.values().copied().sum::<u64>()
            );
        }
    }

    group.finish();
}

criterion_group!(benches, fragmentation);
criterion_main!(benches);
