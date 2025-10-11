use core_sdk_gen::{rest_sdk, openapi::OpenApiSpec};
use std::fs;
use std::path::Path;

#[tokio::test]
async fn test_rest_sdk_generation() {
    // Create a temporary directory for output
    let temp_dir = tempfile::tempdir().unwrap();
    let output_path = temp_dir.path().to_str().unwrap();
    
    // Use the test OpenAPI spec directly
    let openapi_path = "./tests/fixtures/test_openapi.yaml";
    
    // Generate the REST SDK
    let result = rest_sdk::generate_rest_sdk(openapi_path, output_path);
    
    // Check that generation was successful
    assert!(result.is_ok(), "REST SDK generation failed: {:?}", result.err());
    
    // Check that the client file was created
    let client_file = format!("{}/rest_client.rs", output_path);
    assert!(Path::new(&client_file).exists(), "REST client file was not created");
    
    // Check that the file contains expected content
    let content = fs::read_to_string(&client_file).unwrap();
    assert!(content.contains("RestClient"), "Generated client should contain RestClient struct");
    assert!(content.contains("pub async fn"), "Generated client should contain async methods");
    
    // Clean up
    temp_dir.close().unwrap();
}

#[tokio::test]
async fn test_openapi_parsing() {
    // Use the test OpenAPI spec directly
    let openapi_path = "./tests/fixtures/test_openapi.yaml";
    
    // Read and parse the OpenAPI spec
    let spec_content = fs::read_to_string("./tests/fixtures/test_openapi.yaml").unwrap();
    let spec: Result<OpenApiSpec, _> = serde_yaml::from_str(&spec_content);
    
    // Check that parsing was successful
    assert!(spec.is_ok(), "OpenAPI spec parsing failed: {:?}", spec.err());
    
    let spec = spec.unwrap();
    
    // Check that the spec contains expected data
    assert_eq!(spec.openapi, "3.0.3", "OpenAPI version should be 3.0.3");
    assert_eq!(spec.info.title, "Test API", "Title should be 'Test API'");
    assert!(!spec.paths.is_empty(), "Paths should not be empty");
}