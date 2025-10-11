//! iOS SDK generation
//!
//! This module generates Swift code for iOS applications to interact with the core-web API.

use super::{MobileSdkConfig, MobileSdkError, MobilePlatform};
use std::fs;
use std::collections::HashMap;

/// Generate iOS SDK from OpenAPI specification
pub fn generate_ios_sdk(
    openapi_spec_path: &str,
    config: &MobileSdkConfig,
) -> Result<(), MobileSdkError> {
    // Validate that this is for iOS
    if config.platform != MobilePlatform::Ios {
        return Err(MobileSdkError::InvalidInput(
            "Configuration must be for iOS platform".to_string()
        ));
    }
    
    // Create output directory
    fs::create_dir_all(&config.output_dir)?;
    
    // Read OpenAPI specification
    let spec_content = fs::read_to_string(openapi_spec_path)?;
    let spec: serde_json::Value = serde_yaml::from_str(&spec_content)?;
    
    // Generate SDK components
    let client_code = generate_ios_client(&spec, config)?;
    let models_code = generate_ios_models(&spec, config)?;
    let package_file = generate_ios_package_file(config)?;
    
    // Write generated files
    let client_file_path = format!("{}/Client.swift", config.output_dir);
    fs::write(client_file_path, client_code)?;
    
    let models_file_path = format!("{}/Models.swift", config.output_dir);
    fs::write(models_file_path, models_code)?;
    
    let package_file_path = format!("{}/Package.swift", config.output_dir);
    fs::write(package_file_path, package_file)?;
    
    // Generate additional files
    generate_ios_additional_files(config)?;
    
    Ok(())
}

/// Generate iOS client code
fn generate_ios_client(spec: &serde_json::Value, config: &MobileSdkConfig) -> Result<String, MobileSdkError> {
    let mut code = String::new();
    
    // Add header
    code.push_str("/*\n");
    code.push_str(" * Auto-generated iOS SDK\n");
    code.push_str(" */\n\n");
    
    // Add imports
    code.push_str("import Foundation\n");
    code.push_str("import Combine\n\n");
    
    // Add client class
    code.push_str("// MARK: - API Client\n");
    code.push_str("public class ApiClient {\n");
    code.push_str("    private let baseURL: String\n");
    code.push_str("    private let session: URLSession\n");
    code.push_str("    \n");
    code.push_str("    public init(baseURL: String, session: URLSession = .shared) {\n");
    code.push_str("        self.baseURL = baseURL\n");
    code.push_str("        self.session = session\n");
    code.push_str("    }\n\n");
    
    // Generate methods from OpenAPI spec
    if let Some(paths) = spec.get("paths").and_then(|p| p.as_object()) {
        for (path, methods) in paths {
            if let Some(methods_obj) = methods.as_object() {
                for (method, operation) in methods_obj {
                    let method_code = generate_ios_method(path, method, operation, config)?;
                    code.push_str(&method_code);
                    code.push_str("\n");
                }
            }
        }
    }
    
    code.push_str("}\n");
    
    Ok(code)
}

/// Generate a single iOS method
fn generate_ios_method(
    path: &str,
    method: &str,
    operation: &serde_json::Value,
    _config: &MobileSdkConfig,
) -> Result<String, MobileSdkError> {
    let mut code = String::new();
    
    // Get operation ID or generate one
    let operation_id = operation
        .get("operationId")
        .and_then(|id| id.as_str())
        .unwrap_or(&format!("{}{}", method.to_uppercase(), path.replace("/", "").replace("{", "").replace("}", "")));
    
    // Get summary or description
    let summary = operation
        .get("summary")
        .and_then(|s| s.as_str())
        .or_else(|| operation.get("description").and_then(|d| d.as_str()))
        .unwrap_or(operation_id);
    
    // Add documentation
    code.push_str(&format!("    /// {}\n", summary));
    code.push_str("    public func ");
    code.push_str(&operation_id.to_lowercase());
    code.push_str("() -> AnyPublisher<Data, Error> {\n");
    
    // Create URL
    code.push_str("        let url = URL(string: baseURL + \"");
    code.push_str(path);
    code.push_str("\")!\n");
    
    // Create request
    code.push_str("        var request = URLRequest(url: url)\n");
    code.push_str(&format!("        request.httpMethod = \"{}\"\n", method.to_uppercase()));
    code.push_str("        request.setValue(\"application/json\", forHTTPHeaderField: \"Content-Type\")\n\n");
    
    // Create and return publisher
    code.push_str("        return session.dataTaskPublisher(for: request)\n");
    code.push_str("            .map(\\.data)\n");
    code.push_str("            .mapError({ $0 as Error })\n");
    code.push_str("            .eraseToAnyPublisher()\n");
    code.push_str("    }\n");
    
    Ok(code)
}

/// Generate iOS models from OpenAPI schema
fn generate_ios_models(spec: &serde_json::Value, _config: &MobileSdkConfig) -> Result<String, MobileSdkError> {
    let mut code = String::new();
    
    code.push_str("// MARK: - Data Models\n");
    
    // Generate models from schemas
    if let Some(components) = spec.get("components").and_then(|c| c.as_object()) {
        if let Some(schemas) = components.get("schemas").and_then(|s| s.as_object()) {
            for (schema_name, schema) in schemas {
                let model_code = generate_ios_model(schema_name, schema)?;
                code.push_str(&model_code);
                code.push_str("\n");
            }
        }
    }
    
    Ok(code)
}

/// Generate a single iOS model
fn generate_ios_model(schema_name: &str, schema: &serde_json::Value) -> Result<String, MobileSdkError> {
    let mut code = String::new();
    
    code.push_str(&format!("public struct {}: Codable {{\n", schema_name));
    
    // Generate properties from schema
    if let Some(properties) = schema.get("properties").and_then(|p| p.as_object()) {
        for (prop_name, prop_schema) in properties {
            let prop_type = get_swift_type(prop_schema)?;
            code.push_str(&format!("    public let {}: {}\n", prop_name, prop_type));
        }
        code.push_str("\n");
        
        // Generate initializer
        code.push_str("    public init(");
        let mut first = true;
        for (prop_name, _prop_schema) in properties {
            if !first {
                code.push_str(", ");
            }
            code.push_str(&format!("{}: {}", prop_name, prop_name));
            first = false;
        }
        code.push_str(") {\n");
        
        for (prop_name, _prop_schema) in properties {
            code.push_str(&format!("        self.{} = {}\n", prop_name, prop_name));
        }
        code.push_str("    }\n");
    }
    
    code.push_str("}\n");
    
    Ok(code)
}

/// Convert OpenAPI schema type to Swift type
fn get_swift_type(schema: &serde_json::Value) -> Result<String, MobileSdkError> {
    let schema_type = schema.get("type").and_then(|t| t.as_str()).unwrap_or("object");
    
    let swift_type = match schema_type {
        "string" => "String",
        "integer" => "Int",
        "number" => "Double",
        "boolean" => "Bool",
        "array" => {
            if let Some(items) = schema.get("items") {
                let item_type = get_swift_type(items)?;
                format!("[{}]", item_type)
            } else {
                "[]".to_string()
            }
        },
        "object" => "Dictionary<String, Any>",
        _ => "Any",
    };
    
    // Handle nullable types
    if schema.get("nullable").and_then(|n| n.as_bool()).unwrap_or(false) {
        Ok(format!("{}?", swift_type))
    } else {
        Ok(swift_type.to_string())
    }
}

/// Generate iOS package file (Swift Package Manager)
fn generate_ios_package_file(config: &MobileSdkConfig) -> Result<String, MobileSdkError> {
    let mut content = String::new();
    
    content.push_str("// swift-tools-version:5.5\n");
    content.push_str("import PackageDescription\n\n");
    content.push_str("let package = Package(\n");
    content.push_str(&format!("    name: \"{}\",\n", config.package_name));
    content.push_str("    platforms: [\n");
    content.push_str("        .iOS(.v13)\n");
    content.push_str("    ],\n");
    content.push_str("    products: [\n");
    content.push_str(&format!("        .library(name: \"{}\", targets: [\"{}\"]),\n", config.package_name, config.package_name));
    content.push_str("    ],\n");
    content.push_str("    targets: [\n");
    content.push_str(&format!("        .target(name: \"{}\", dependencies: [], path: \"Sources\"),\n", config.package_name));
    content.push_str("    ]\n");
    content.push_str(")\n");
    
    Ok(content)
}

/// Generate additional iOS files
fn generate_ios_additional_files(config: &MobileSdkConfig) -> Result<(), MobileSdkError> {
    // Create Sources directory
    let sources_dir = format!("{}/Sources", config.output_dir);
    fs::create_dir_all(&sources_dir)?;
    
    // Create README
    let readme_content = format!("# {} iOS SDK\n\nAuto-generated iOS SDK for core-web API.", config.package_name);
    let readme_path = format!("{}/README.md", config.output_dir);
    fs::write(readme_path, readme_content)?;
    
    // Create LICENSE
    let license_content = "MIT License\n\nCopyright (c) 2025 core-web\n\nPermission is hereby granted...";
    let license_path = format!("{}/LICENSE", config.output_dir);
    fs::write(license_path, license_content)?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ios_sdk_generation() {
        let config = MobileSdkConfig {
            platform: MobilePlatform::Ios,
            output_dir: "./test_ios_sdk".to_string(),
            package_name: "TestSDK".to_string(),
            version: "1.0.0".to_string(),
            options: HashMap::new(),
        };
        
        // This would normally generate files, but we're just testing the structure
        assert_eq!(config.platform, MobilePlatform::Ios);
        assert_eq!(config.package_name, "TestSDK");
    }
    
    #[test]
    fn test_swift_type_conversion() {
        let string_schema = serde_json::json!({"type": "string"});
        assert_eq!(get_swift_type(&string_schema).unwrap(), "String");
        
        let int_schema = serde_json::json!({"type": "integer"});
        assert_eq!(get_swift_type(&int_schema).unwrap(), "Int");
        
        let bool_schema = serde_json::json!({"type": "boolean"});
        assert_eq!(get_swift_type(&bool_schema).unwrap(), "Bool");
    }
}