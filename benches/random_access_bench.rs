use criterion::{
    BenchmarkId, Criterion, Throughput,
    criterion_group, criterion_main,
};
use hybrid_arena::{BumpArena, SlotArena};
use slotmap::{DenseSlotMap, SlotMap};
use std::hint::black_box;
use std::time::Duration;

fn shuffle<T>(values: &mut [T]) {
    let mut state = 0x9E3779B97F4A7C15u64;

    for i in (1..values.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;

        let j = (state % (i as u64 + 1)) as usize;
        values.swap(i, j);
    }
}

macro_rules! access_suite {
    ($group:expr, $name:literal, $size:expr,
     $create:expr, $insert:expr, $get:expr) => {{
        for random in [false, true] {
            let mode = if random { "random" } else { "sequential" };

            $group.bench_function(
                BenchmarkId::new(
                    format!("{}/{}", $name, mode),
                    $size,
                ),
                |b| {
                    let mut arena = ($create)($size);
                    let mut ids: Vec<_> = (0..$size)
                        .map(|i| ($insert)(&mut arena, i as u64))
                        .collect();

                    if random {
                        shuffle(&mut ids);
                    }

                    b.iter(|| {
                        let mut sum = 0u64;
                        for id in &ids {
                            sum = sum.wrapping_add(($get)(&arena, *id));
                        }
                        black_box(sum)
                    });
                },
            );
        }
    }};
}

fn random_access(c: &mut Criterion) {
    let mut group = c.benchmark_group("access");

    group.sample_size(20);
    group.measurement_time(Duration::from_secs(3));

    for size in [10_000usize, 100_000, 1_000_000, 10_000_000] {
        group.throughput(Throughput::Elements(size as u64));

        access_suite!(
            group, "bump", size,
            BumpArena::<u64>::with_capacity,
            |a: &mut BumpArena<u64>, v| a.alloc(v).unwrap(),
            |a: &BumpArena<u64>, id| *a.get(id).unwrap()
        );

        access_suite!(
            group, "slot", size,
            SlotArena::<u64>::with_capacity,
            |a: &mut SlotArena<u64>, v| a.alloc(v).unwrap(),
            |a: &SlotArena<u64>, id| *a.get(id).unwrap()
        );

        access_suite!(
            group, "slotmap", size,
            SlotMap::<slotmap::DefaultKey, u64>::with_capacity,
            |a: &mut SlotMap<slotmap::DefaultKey, u64>, v| a.insert(v),
            |a: &SlotMap<slotmap::DefaultKey, u64>, id| *a.get(id).unwrap()
        );

        access_suite!(
            group, "dense_slotmap", size,
            DenseSlotMap::<slotmap::DefaultKey, u64>::with_capacity,
            |a: &mut DenseSlotMap<slotmap::DefaultKey, u64>, v| a.insert(v),
            |a: &DenseSlotMap<slotmap::DefaultKey, u64>, id| *a.get(id).unwrap()
        );
    }

    group.finish();
}

criterion_group!(benches, random_access);
criterion_main!(benches);
