use core_codegen::{CodeGenerator, CodeTemplate, TemplateContext, FieldDefinition};
use tempfile::tempdir;

#[test]
fn test_code_template_creation() {
    let template = CodeTemplate {
        name: "test-template".to_string(),
        description: "A test template".to_string(),
        template: "Hello, {{name}}!".to_string(),
        output_path: "output.txt".to_string(),
    };
    
    assert_eq!(template.name, "test-template");
    assert_eq!(template.description, "A test template");
    assert_eq!(template.template, "Hello, {{name}}!");
    assert_eq!(template.output_path, "output.txt");
}

#[test]
fn test_code_generator() {
    let mut generator = CodeGenerator::new();
    
    let template = CodeTemplate {
        name: "greeting".to_string(),
        description: "A greeting template".to_string(),
        template: "Hello, {{additional_data.name}}!".to_string(),
        output_path: "greeting.txt".to_string(),
    };
    
    assert!(generator.add_template(template).is_ok());
    
    assert_eq!(generator.list_templates().len(), 1);
    
    let retrieved_template = generator.get_template("greeting");
    assert!(retrieved_template.is_some());
    assert_eq!(retrieved_template.unwrap().name, "greeting");
    
    let mut additional_data = std::collections::HashMap::new();
    additional_data.insert("name".to_string(), "World".to_string());
    
    let context = TemplateContext {
        project_name: "test-project".to_string(),
        module_name: "test".to_string(),
        struct_name: "TestStruct".to_string(),
        fields: vec![],
        additional_data,
    };
    
    let result = generator.generate_code("greeting", &context);
    if let Err(e) = &result {
        eprintln!("Template rendering error: {}", e);
    }
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "Hello, World!");
    
    let removed_template = generator.remove_template("greeting");
    assert!(removed_template.is_some());
    assert_eq!(generator.list_templates().len(), 0);
}

#[test]
fn test_builtin_templates() {
    let mut generator = CodeGenerator::new();
    assert!(generator.add_builtin_templates().is_ok());
    
    assert!(generator.get_template("rust_struct").is_some());
    assert!(generator.get_template("rust_service").is_some());
    
    let fields = vec![
        FieldDefinition {
            name: "id".to_string(),
            field_type: "String".to_string(),
            is_optional: false,
        },
        FieldDefinition {
            name: "name".to_string(),
            field_type: "String".to_string(),
            is_optional: false,
        },
        FieldDefinition {
            name: "email".to_string(),
            field_type: "String".to_string(),
            is_optional: true,
        },
    ];
    
    let context = TemplateContext {
        project_name: "test-project".to_string(),
        module_name: "user".to_string(),
        struct_name: "User".to_string(),
        fields,
        additional_data: std::collections::HashMap::new(),
    };
    
    let struct_result = generator.generate_code("rust_struct", &context);
    assert!(struct_result.is_ok());
    let struct_code = struct_result.unwrap();
    assert!(struct_code.contains("pub struct User"));
    assert!(struct_code.contains("pub id: String"));
    assert!(struct_code.contains("pub name: String"));
    assert!(struct_code.contains("pub email: Option<String>"));
    
    let service_result = generator.generate_code("rust_service", &context);
    assert!(service_result.is_ok());
    let service_code = service_result.unwrap();
    assert!(service_code.contains("pub struct UserService"));
    assert!(service_code.contains("create_user"));
    assert!(service_code.contains("get_user"));
}

#[tokio::test]
async fn test_code_generation_to_file() {
    let mut generator = CodeGenerator::new();
    assert!(generator.add_builtin_templates().is_ok());
    
    let fields = vec![
        FieldDefinition {
            name: "title".to_string(),
            field_type: "String".to_string(),
            is_optional: false,
        },
        FieldDefinition {
            name: "content".to_string(),
            field_type: "String".to_string(),
            is_optional: false,
        },
    ];
    
    let context = TemplateContext {
        project_name: "test-project".to_string(),
        module_name: "post".to_string(),
        struct_name: "Post".to_string(),
        fields,
        additional_data: std::collections::HashMap::new(),
    };
    
    // Create a temporary directory for testing
    let temp_dir = tempdir().unwrap();
    let struct_file_path = temp_dir.path().join("post.rs");
    let service_file_path = temp_dir.path().join("post_service.rs");
    
    // Generate struct to file
    assert!(generator.generate_code_to_file(
        "rust_struct", 
        &context, 
        Some(struct_file_path.to_str().unwrap())
    ).await.is_ok());
    
    // Generate service to file
    assert!(generator.generate_code_to_file(
        "rust_service", 
        &context, 
        Some(service_file_path.to_str().unwrap())
    ).await.is_ok());
    
    // Check that files were created
    assert!(struct_file_path.exists());
    assert!(service_file_path.exists());
    
    // Check file contents
    let struct_content = tokio::fs::read_to_string(&struct_file_path).await.unwrap();
    assert!(struct_content.contains("pub struct Post"));
    
    let service_content = tokio::fs::read_to_string(&service_file_path).await.unwrap();
    assert!(service_content.contains("pub struct PostService"));
}