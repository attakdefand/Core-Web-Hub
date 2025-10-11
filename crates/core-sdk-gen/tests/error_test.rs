use core_sdk_gen::error::SdkError;
use std::io;

#[test]
fn test_sdk_error() {
    // Test IO error conversion
    let io_error = io::Error::new(io::ErrorKind::NotFound, "file not found");
    let sdk_error: SdkError = io_error.into();
    
    match sdk_error {
        SdkError::Io(_) => {}, // Expected
        _ => panic!("Expected Io error"),
    }
    
    // Test Display implementation
    let error = SdkError::Generation("test error".to_string());
    let error_string = format!("{}", error);
    assert!(error_string.contains("Generation error"));
    
    // Test FileNotFound error
    let error = SdkError::FileNotFound("test.txt".to_string());
    let error_string = format!("{}", error);
    assert!(error_string.contains("File not found"));
    assert!(error_string.contains("test.txt"));
}