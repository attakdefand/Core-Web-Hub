//! Core SDK Generator
//!
//! This crate provides functionality for auto-generating client SDKs for both
//! REST and gRPC APIs, as well as comprehensive API documentation.

/// Module for REST client SDK generation
pub mod rest_sdk;

/// Module for gRPC client SDK generation
pub mod grpc_sdk;

/// Module for mobile SDK generation (iOS and Android)
pub mod mobile_sdk;

/// Module for API documentation generation
pub mod api_docs;

/// Module for OpenAPI specification utilities
pub mod openapi;

/// Module for protobuf utilities
#[cfg(feature = "protobuf")]  // Only compile when protobuf feature is enabled
pub mod protobuf;

/// Error types for the SDK generator
pub mod error;