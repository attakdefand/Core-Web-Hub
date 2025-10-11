//! Benchmark tests for core-web performance

#![cfg(feature = "benchmarking")]

use core_performance::optimizer;
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_optimization_config_creation(c: &mut Criterion) {
    c.bench_function("optimization_config_creation", |b| {
        b.iter(|| {
            let config = optimizer::OptimizationConfig::default();
            black_box(config);
        })
    });
}

fn benchmark_apply_optimizations(c: &mut Criterion) {
    let config = optimizer::OptimizationConfig::default();
    c.bench_function("apply_optimizations", |b| {
        b.iter(|| {
            optimizer::apply_optimizations(black_box(&config));
        })
    });
}

fn benchmark_database_optimization(c: &mut Criterion) {
    c.bench_function("database_optimization", |b| {
        b.iter(|| {
            optimizer::optimize_database_queries();
        })
    });
}

fn benchmark_http_optimization(c: &mut Criterion) {
    c.bench_function("http_optimization", |b| {
        b.iter(|| {
            optimizer::optimize_http_responses();
        })
    });
}

criterion_group!(
    benches,
    benchmark_optimization_config_creation,
    benchmark_apply_optimizations,
    benchmark_database_optimization,
    benchmark_http_optimization
);
criterion_main!(benches);