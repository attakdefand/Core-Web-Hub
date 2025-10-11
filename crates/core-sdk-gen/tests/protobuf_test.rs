use core_sdk_gen::protobuf::*;

#[test]
fn test_protobuf_structs() {
    // Test Service struct
    let service = Service {
        name: "TestService".to_string(),
        methods: vec![],
    };
    assert_eq!(service.name, "TestService");
    
    // Test Method struct
    let method = Method {
        name: "TestMethod".to_string(),
        input_type: "TestRequest".to_string(),
        output_type: "TestResponse".to_string(),
        is_client_streaming: false,
        is_server_streaming: false,
    };
    assert_eq!(method.name, "TestMethod");
    assert_eq!(method.input_type, "TestRequest");
    
    // Test Message struct
    let message = Message {
        name: "TestMessage".to_string(),
        fields: vec![],
    };
    assert_eq!(message.name, "TestMessage");
    
    // Test Field struct
    let field = Field {
        name: "test_field".to_string(),
        field_type: FieldType::String,
        number: 1,
        label: FieldLabel::Optional,
    };
    assert_eq!(field.name, "test_field");
    assert_eq!(field.number, 1);
    
    // Test FileDescriptor struct
    let file_descriptor = FileDescriptor {
        package: "test.package".to_string(),
        services: vec![service],
        messages: vec![message],
        enums: vec![],
    };
    assert_eq!(file_descriptor.package, "test.package");
}