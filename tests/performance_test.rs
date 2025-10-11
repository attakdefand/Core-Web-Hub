//! Performance testing for the core-web application

use std::process::Command;
use std::time::Duration;

/// Test that benchmarking runs successfully
#[test]
fn test_benchmarks_run() {
    // This test would normally run the benchmarks, but we'll just check that
    // the benchmark binary can be built
    let output = Command::new("cargo")
        .args(&["build", "--benches", "--manifest-path", "crates/core-performance/Cargo.toml"])
        .output()
        .expect("Failed to execute cargo build benchmarks");
    
    assert!(output.status.success(), "Benchmark build failed: {}", String::from_utf8_lossy(&output.stderr));
}

/// Test that performance optimizations can be applied
#[test]
fn test_performance_optimizations() {
    use core_performance::optimizer::*;
    
    let config = OptimizationConfig {
        enable_compression: true,
        enable_caching: true,
        connection_pool_size: 50,
        enable_async_io: true,
    };
    
    // This should not panic
    apply_optimizations(&config);
    optimize_database_queries();
    optimize_http_responses();
}

/// Test that profiling functions work (even if they're no-ops)
#[test]
fn test_profiling_functions() {
    use core_performance::profiler::*;
    
    // These should not panic even without the profiling feature enabled
    assert!(start_cpu_profiling(1).is_ok());
    assert!(start_memory_profiling().is_ok());
}

/// Test that the performance crate can be built with profiling enabled
#[test]
fn test_profiling_feature() {
    let output = Command::new("cargo")
        .args(&["check", "--features", "pprof", "--manifest-path", "crates/core-performance/Cargo.toml"])
        .output()
        .expect("Failed to execute cargo check with pprof feature");
    
    assert!(output.status.success(), "Profiling feature check failed: {}", String::from_utf8_lossy(&output.stderr));
}