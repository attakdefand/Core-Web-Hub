//! Tests for the core-performance crate

use core_performance::{profiler, optimizer};

#[test]
fn test_optimization_config_default() {
    let config = optimizer::OptimizationConfig::default();
    assert_eq!(config.enable_compression, true);
    assert_eq!(config.enable_caching, true);
    assert_eq!(config.connection_pool_size, 100);
    assert_eq!(config.enable_async_io, true);
}

#[test]
fn test_apply_optimizations() {
    let config = optimizer::OptimizationConfig::default();
    // This should not panic
    optimizer::apply_optimizations(&config);
}

#[test]
fn test_database_optimization() {
    // This should not panic
    optimizer::optimize_database_queries();
}

#[test]
fn test_http_optimization() {
    // This should not panic
    optimizer::optimize_http_responses();
}

#[test]
fn test_profiler_functions() {
    // These should not panic even without the profiling feature enabled
    assert!(profiler::start_cpu_profiling(1).is_ok());
    assert!(profiler::start_memory_profiling().is_ok());
}