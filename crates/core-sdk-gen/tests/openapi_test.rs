use core_sdk_gen::openapi::*;

#[test]
fn test_openapi_structs() {
    // Test OpenApiSpec struct
    let spec = OpenApiSpec {
        openapi: "3.0.3".to_string(),
        info: Info {
            title: "Test API".to_string(),
            version: "1.0.0".to_string(),
            description: Some("Test API description".to_string()),
        },
        paths: std::collections::HashMap::new(),
        components: None,
    };
    assert_eq!(spec.openapi, "3.0.3");
    assert_eq!(spec.info.title, "Test API");
    
    // Test PathItem struct
    let _path_item = PathItem {
        get: None,
        put: None,
        post: None,
        delete: None,
        patch: None,
    };
    // Just testing that it can be created
    
    // Test Operation struct
    let operation = Operation {
        summary: Some("Test operation".to_string()),
        description: Some("Test operation description".to_string()),
        responses: std::collections::HashMap::new(),
        parameters: None,
        request_body: None,
    };
    assert_eq!(operation.summary, Some("Test operation".to_string()));
    
    // Test Schema struct
    let schema = Schema {
        schema_type: Some("string".to_string()),
        properties: None,
        items: None,
        required: None,
    };
    assert_eq!(schema.schema_type, Some("string".to_string()));
}