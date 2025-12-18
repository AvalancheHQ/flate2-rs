use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use flate2::read::{DeflateDecoder, GzDecoder, ZlibDecoder};
use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};
use flate2::Compression;
use std::io::{Read, Write};

fn generate_test_data(size: usize) -> Vec<u8> {
    let pattern = b"The quick brown fox jumps over the lazy dog. 0123456789 ";
    pattern.iter().cycle().take(size).copied().collect()
}

fn compress_deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn compress_gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn compress_zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn bench_deflate_decompression(c: &mut Criterion) {
    let sizes = [1024, 10 * 1024, 100 * 1024, 1024 * 1024]; // 1KB, 10KB, 100KB, 1MB

    for size in sizes {
        let data = generate_test_data(size);
        let compressed = compress_deflate(&data);

        let mut group = c.benchmark_group("deflate_decompress");
        group.throughput(Throughput::Bytes(size as u64));

        group.bench_function(format!("{}_bytes", size), |b| {
            b.iter(|| {
                let mut decoder = DeflateDecoder::new(black_box(&compressed[..]));
                let mut decompressed = Vec::new();
                decoder.read_to_end(&mut decompressed).unwrap();
                decompressed
            });
        });

        group.finish();
    }
}

fn bench_gzip_decompression(c: &mut Criterion) {
    let sizes = [1024, 10 * 1024, 100 * 1024, 1024 * 1024]; // 1KB, 10KB, 100KB, 1MB

    for size in sizes {
        let data = generate_test_data(size);
        let compressed = compress_gzip(&data);

        let mut group = c.benchmark_group("gzip_decompress");
        group.throughput(Throughput::Bytes(size as u64));

        group.bench_function(format!("{}_bytes", size), |b| {
            b.iter(|| {
                let mut decoder = GzDecoder::new(black_box(&compressed[..]));
                let mut decompressed = Vec::new();
                decoder.read_to_end(&mut decompressed).unwrap();
                decompressed
            });
        });

        group.finish();
    }
}

fn bench_zlib_decompression(c: &mut Criterion) {
    let sizes = [1024, 10 * 1024, 100 * 1024, 1024 * 1024]; // 1KB, 10KB, 100KB, 1MB

    for size in sizes {
        let data = generate_test_data(size);
        let compressed = compress_zlib(&data);

        let mut group = c.benchmark_group("zlib_decompress");
        group.throughput(Throughput::Bytes(size as u64));

        group.bench_function(format!("{}_bytes", size), |b| {
            b.iter(|| {
                let mut decoder = ZlibDecoder::new(black_box(&compressed[..]));
                let mut decompressed = Vec::new();
                decoder.read_to_end(&mut decompressed).unwrap();
                decompressed
            });
        });

        group.finish();
    }
}

criterion_group!(
    benches,
    bench_deflate_decompression,
    bench_gzip_decompression,
    bench_zlib_decompression
);
criterion_main!(benches);
