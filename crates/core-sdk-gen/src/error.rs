//! Error types for the SDK generator

use std::fmt;

/// SDK Generation Error
#[derive(Debug)]
pub enum SdkError {
    /// IO error
    Io(std::io::Error),
    /// Serialization error
    Serialization(String),
    /// Generation error
    Generation(String),
    /// File not found error
    FileNotFound(String),
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SdkError::Io(e) => write!(f, "IO error: {}", e),
            SdkError::Serialization(e) => write!(f, "Serialization error: {}", e),
            SdkError::Generation(e) => write!(f, "Generation error: {}", e),
            SdkError::FileNotFound(e) => write!(f, "File not found: {}", e),
        }
    }
}

impl std::error::Error for SdkError {}

impl From<std::io::Error> for SdkError {
    fn from(error: std::io::Error) -> Self {
        SdkError::Io(error)
    }
}

impl From<serde_json::Error> for SdkError {
    fn from(error: serde_json::Error) -> Self {
        SdkError::Serialization(error.to_string())
    }
}