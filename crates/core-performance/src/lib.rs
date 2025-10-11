//! Performance optimization and testing utilities for the core-web application.
//!
//! This crate provides:
//! - Profiling utilities for CPU and memory analysis
//! - Performance optimization helpers
//! - Benchmarking infrastructure
//! - Horizontal scaling and load distribution
//! - Multi-region deployment support
//! - Load testing and optimization utilities

pub mod profiler;
pub mod optimizer;
pub mod scaling;
pub mod load_testing;

pub use profiler::*;
pub use optimizer::*;
pub use scaling::*;
pub use load_testing::*;