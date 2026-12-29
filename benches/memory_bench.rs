use criterion::{
    BenchmarkId, Criterion, Throughput,
    criterion_group, criterion_main,
};
use hybrid_arena::{BumpArena, Id, Slot, SlotArena};
use std::hint::black_box;
use std::mem::size_of;
use std::time::Duration;

fn footprint<const N: usize>() {
    println!(
        "Payload: {} bytes | Id: {} bytes | Slot: {} bytes",
        size_of::<[u8; N]>(),
        size_of::<Id<[u8; N]>>(),
        size_of::<Slot<[u8; N]>>(),
    );

    for count in [100_000usize, 1_000_000, 10_000_000] {
        println!(
            "  {:>10} items: bump payload {:>10.2} MiB, \
             slot storage {:>10.2} MiB, external IDs {:>10.2} MiB, \
             full free list {:>10.2} MiB",
            count,
            (count * size_of::<[u8; N]>()) as f64 / 1_048_576.0,
            (count * size_of::<Slot<[u8; N]>>()) as f64 / 1_048_576.0,
            (count * size_of::<Id<[u8; N]>>()) as f64 / 1_048_576.0,
            (count * size_of::<u32>()) as f64 / 1_048_576.0,
        );
    }
}

fn payload_size<const N: usize>(c: &mut Criterion) {
    let mut group = c.benchmark_group(format!("payload/{}bytes", N));

    group.sample_size(20);
    group.measurement_time(Duration::from_secs(3));

    for size in [10_000usize, 100_000, 1_000_000] {
        group.throughput(Throughput::Elements(size as u64));

        group.bench_function(
            BenchmarkId::new("bump/allocation", size),
            |b| {
                b.iter(|| {
                    let mut arena = BumpArena::with_capacity(size);

                    for i in 0..size {
                        let value = black_box([i as u8; N]);
                        black_box(arena.alloc(value).unwrap());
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
                        let value = black_box([i as u8; N]);
                        black_box(arena.alloc(value).unwrap());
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
                    arena.alloc([i as u8; N]).unwrap();
                }

                b.iter(|| {
                    let sum: u64 = arena.iter()
                        .map(|value| value[0] as u64)
                        .sum();

                    black_box(sum)
                });
            },
        );

        group.bench_function(
            BenchmarkId::new("slot/iteration", size),
            |b| {
                let mut arena = SlotArena::with_capacity(size);

                for i in 0..size {
                    arena.alloc([i as u8; N]).unwrap();
                }

                b.iter(|| {
                    let sum: u64 = arena.iter()
                        .map(|value| value[0] as u64)
                        .sum();

                    black_box(sum)
                });
            },
        );
    }

    group.finish();
}

fn memory(c: &mut Criterion) {
    println!("=== Theoretical memory footprint ===");
    println!("Excludes allocator overhead and unused capacity.");

    footprint::<8>();
    footprint::<64>();
    footprint::<256>();

    payload_size::<8>(c);
    payload_size::<64>(c);
    payload_size::<256>(c);
}

criterion_group!(benches, memory);
criterion_main!(benches);
