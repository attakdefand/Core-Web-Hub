//! Mobile SDK generation module
//!
//! This module provides functionality for generating mobile SDKs for iOS (Swift) and Android (Kotlin).

pub mod ios_sdk;
pub mod android_sdk;

/// Mobile SDK generation error
#[derive(Debug, thiserror::Error)]
pub enum MobileSdkError {
    /// I/O error
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    
    /// JSON serialization error
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    /// YAML parsing error
    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    
    /// Template rendering error
    #[error("Template error: {0}")]
    Template(String),
    
    /// Invalid input
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

/// Mobile platform types
#[derive(Debug, Clone, PartialEq)]
pub enum MobilePlatform {
    /// iOS platform (Swift)
    Ios,
    /// Android platform (Kotlin)
    Android,
}

/// Mobile SDK configuration
#[derive(Debug, Clone)]
pub struct MobileSdkConfig {
    /// Platform to generate SDK for
    pub platform: MobilePlatform,
    /// Output directory
    pub output_dir: String,
    /// Package name/bundle identifier
    pub package_name: String,
    /// SDK version
    pub version: String,
    /// Additional configuration options
    pub options: std::collections::HashMap<String, String>,
}