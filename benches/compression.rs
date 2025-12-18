use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};
use flate2::Compression;
use std::io::Write;

fn generate_test_data(size: usize) -> Vec<u8> {
    // Generate realistic test data with some repetition for compression
    let pattern = b"The quick brown fox jumps over the lazy dog. 0123456789 ";
    pattern.iter().cycle().take(size).copied().collect()
}

fn bench_deflate_compression(c: &mut Criterion) {
    let sizes = [1024, 10 * 1024, 100 * 1024, 1024 * 1024]; // 1KB, 10KB, 100KB, 1MB

    for size in sizes {
        let data = generate_test_data(size);
        let mut group = c.benchmark_group("deflate_compress");
        group.throughput(Throughput::Bytes(size as u64));

        group.bench_function(format!("{}_bytes", size), |b| {
            b.iter(|| {
                let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
                encoder.write_all(black_box(&data)).unwrap();
                encoder.finish().unwrap()
            });
        });

        group.finish();
    }
}

fn bench_gzip_compression(c: &mut Criterion) {
    let sizes = [1024, 10 * 1024, 100 * 1024, 1024 * 1024]; // 1KB, 10KB, 100KB, 1MB

    for size in sizes {
        let data = generate_test_data(size);
        let mut group = c.benchmark_group("gzip_compress");
        group.throughput(Throughput::Bytes(size as u64));

        group.bench_function(format!("{}_bytes", size), |b| {
            b.iter(|| {
                let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
                encoder.write_all(black_box(&data)).unwrap();
                encoder.finish().unwrap()
            });
        });

        group.finish();
    }
}

fn bench_zlib_compression(c: &mut Criterion) {
    let sizes = [1024, 10 * 1024, 100 * 1024, 1024 * 1024]; // 1KB, 10KB, 100KB, 1MB

    for size in sizes {
        let data = generate_test_data(size);
        let mut group = c.benchmark_group("zlib_compress");
        group.throughput(Throughput::Bytes(size as u64));

        group.bench_function(format!("{}_bytes", size), |b| {
            b.iter(|| {
                let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
                encoder.write_all(black_box(&data)).unwrap();
                encoder.finish().unwrap()
            });
        });

        group.finish();
    }
}

fn bench_compression_levels(c: &mut Criterion) {
    let data = generate_test_data(10 * 1024); // 10KB
    let levels = [
        Compression::fast(),
        Compression::default(),
        Compression::best(),
    ];
    let level_names = ["fast", "default", "best"];

    for (level, name) in levels.iter().zip(level_names.iter()) {
        c.bench_function(&format!("gzip_level_{}", name), |b| {
            b.iter(|| {
                let mut encoder = GzEncoder::new(Vec::new(), *level);
                encoder.write_all(black_box(&data)).unwrap();
                encoder.finish().unwrap()
            });
        });
    }
}

criterion_group!(
    benches,
    bench_deflate_compression,
    bench_gzip_compression,
    bench_zlib_compression,
    bench_compression_levels
);
criterion_main!(benches);
