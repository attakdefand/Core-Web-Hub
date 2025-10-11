use core_sdk_gen::grpc_sdk;

#[tokio::test]
async fn test_grpc_sdk_generation() {
    // Create a temporary directory for output
    let temp_dir = tempfile::tempdir().unwrap();
    let output_path = temp_dir.path().to_str().unwrap();
    
    // Path to the test proto file (we'll create a simple one for testing)
    let proto_path = "./tests/fixtures/test.proto";
    
    // Generate the gRPC SDK
    let result = grpc_sdk::generate_grpc_sdk(proto_path, output_path);
    
    // Check that generation was successful
    assert!(result.is_ok(), "gRPC SDK generation failed: {:?}", result.err());
    
    // Check that the client file was created
    let client_file = format!("{}/grpc_client.rs", output_path);
    assert!(std::path::Path::new(&client_file).exists(), "gRPC client file was not created");
    
    // Check that the file contains expected content
    let content = std::fs::read_to_string(&client_file).unwrap();
    assert!(content.contains("GrpcClient"), "Generated client should contain GrpcClient struct");
    assert!(content.contains("pub async fn"), "Generated client should contain async methods");
    assert!(content.contains("todo!"), "Generated client should contain todo! macros for implementation");
    
    // Clean up
    temp_dir.close().unwrap();
}