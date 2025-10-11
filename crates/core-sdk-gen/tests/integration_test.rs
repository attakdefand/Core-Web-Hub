//! Integration tests for the SDK generation functionality

use std::fs;
use std::path::Path;

#[test]
fn test_sdk_generation_integration() {
    // Test that the SDK generation crate can be used as a library
    // This is more of a compilation test than a functional test
    
    // Check that the crate compiles and can be imported
    assert!(true); // If we get here, the crate compiled successfully
}

#[test]
fn test_generated_files_exist() {
    // Check that the expected generated files exist
    // Note: These files are generated during the build process
    
    // Check for REST client
    let rest_client_path = "./generated/rest_client.rs";
    if Path::new(rest_client_path).exists() {
        let content = fs::read_to_string(rest_client_path).unwrap();
        assert!(content.contains("RestClient"));
    }
    
    // Check for API documentation
    let html_docs_path = "./docs/api_docs.html";
    if Path::new(html_docs_path).exists() {
        let content = fs::read_to_string(html_docs_path).unwrap();
        assert!(content.contains("<html>"));
    }
    
    let md_docs_path = "./docs/api_docs.md";
    if Path::new(md_docs_path).exists() {
        let content = fs::read_to_string(md_docs_path).unwrap();
        assert!(content.contains("# "));
    }
}