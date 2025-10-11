use core_sdk_gen::api_docs;
use std::fs;

#[tokio::test]
async fn test_api_docs_html_generation() {
    // Create a temporary directory for output
    let temp_dir = tempfile::tempdir().unwrap();
    let output_path = temp_dir.path().to_str().unwrap();
    
    // Path to the test OpenAPI spec
    let openapi_path = "./tests/fixtures/test_openapi.yaml";
    
    // Generate the HTML documentation
    let result = api_docs::generate_api_docs(openapi_path, output_path);
    
    // Check that generation was successful
    assert!(result.is_ok(), "API documentation generation failed: {:?}", result.err());
    
    // Check that the HTML file was created
    let html_file = format!("{}/api_docs.html", output_path);
    assert!(std::path::Path::new(&html_file).exists(), "HTML documentation file was not created");
    
    // Check that the HTML file contains expected content
    let content = fs::read_to_string(&html_file).unwrap();
    assert!(content.contains("<html>"), "Generated HTML should contain html tag");
    assert!(content.contains("<title>"), "Generated HTML should contain title tag");
    assert!(content.contains("Test API"), "Generated HTML should contain the API title");
    
    // Clean up
    temp_dir.close().unwrap();
}

#[tokio::test]
async fn test_api_docs_markdown_generation() {
    // Create a temporary directory for output
    let temp_dir = tempfile::tempdir().unwrap();
    let output_path = temp_dir.path().to_str().unwrap();
    
    // Path to the test OpenAPI spec
    let openapi_path = "./tests/fixtures/test_openapi.yaml";
    
    // Generate the Markdown documentation
    let result = api_docs::generate_api_docs(openapi_path, output_path);
    
    // Check that generation was successful
    assert!(result.is_ok(), "API documentation generation failed: {:?}", result.err());
    
    // Check that the Markdown file was created
    let md_file = format!("{}/api_docs.md", output_path);
    assert!(std::path::Path::new(&md_file).exists(), "Markdown documentation file was not created");
    
    // Check that the Markdown file contains expected content
    let content = fs::read_to_string(&md_file).unwrap();
    assert!(content.contains("# "), "Generated Markdown should contain headings");
    assert!(content.contains("Test API"), "Generated Markdown should contain the API title");
    assert!(content.contains("## "), "Generated Markdown should contain subheadings");
    
    // Clean up
    temp_dir.close().unwrap();
}