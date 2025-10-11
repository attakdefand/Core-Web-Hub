//! REST client SDK generation

use crate::{error::SdkError, openapi::OpenApiSpec};
use std::fs;

/// Generate REST client SDK from OpenAPI specification
pub fn generate_rest_sdk(
    openapi_spec_path: &str,
    output_dir: &str,
) -> Result<(), SdkError> {
    // Read the OpenAPI specification
    let spec_content = fs::read_to_string(openapi_spec_path)?;
    let spec: OpenApiSpec = crate::openapi::parse_openapi_spec(&spec_content)?;
    
    // Create output directory if it doesn't exist
    fs::create_dir_all(output_dir)?;
    
    // Generate the client code
    let client_code = generate_client_code(&spec)?;
    
    // Write the generated code to file
    let output_file = format!("{}/rest_client.rs", output_dir);
    fs::write(output_file, client_code)?;
    
    // Generate models
    generate_models(&spec, output_dir)?;
    
    Ok(())
}

/// Generate client code from OpenAPI specification
fn generate_client_code(spec: &OpenApiSpec) -> Result<String, SdkError> {
    let mut code = String::new();
    
    // Add module header
    code.push_str("//! Auto-generated REST client\n\n");
    code.push_str("use reqwest;\n");
    code.push_str("use serde::{Deserialize, Serialize};\n\n");
    
    // Add client struct
    code.push_str("#[derive(Debug, Clone)]\n");
    code.push_str("pub struct RestClient {\n");
    code.push_str("    client: reqwest::Client,\n");
    code.push_str("    base_url: String,\n");
    code.push_str("}\n\n");
    
    // Add client implementation
    code.push_str("impl RestClient {\n");
    code.push_str("    pub fn new(base_url: impl Into<String>) -> Self {\n");
    code.push_str("        Self {\n");
    code.push_str("            client: reqwest::Client::new(),\n");
    code.push_str("            base_url: base_url.into(),\n");
    code.push_str("        }\n");
    code.push_str("    }\n\n");
    
    // Generate methods for each path operation
    for (path, path_item) in &spec.paths {
        if let Some(get_op) = &path_item.get {
            code.push_str(&generate_method(path, "GET", get_op)?);
        }
        if let Some(post_op) = &path_item.post {
            code.push_str(&generate_method(path, "POST", post_op)?);
        }
        if let Some(put_op) = &path_item.put {
            code.push_str(&generate_method(path, "PUT", put_op)?);
        }
        if let Some(delete_op) = &path_item.delete {
            code.push_str(&generate_method(path, "DELETE", delete_op)?);
        }
    }
    
    code.push_str("}\n");
    
    Ok(code)
}

/// Generate a method for a path operation
fn generate_method(
    path: &str,
    method: &str,
    operation: &crate::openapi::Operation,
) -> Result<String, SdkError> {
    let mut method_code = String::new();
    
    // Generate method signature
    let method_name = generate_method_name(path, method);
    method_code.push_str(&format!("    pub async fn {}(&self", method_name));
    
    // Add parameters
    if let Some(params) = &operation.parameters {
        for param in params {
            method_code.push_str(&format!(", {}: {}", 
                param.name, 
                map_schema_to_rust_type(&param.schema)
            ));
        }
    }
    
    method_code.push_str(") -> Result<String, reqwest::Error> {\n");
    
    // Generate URL construction
    let url_path = convert_path_params(path);
    method_code.push_str(&format!("        let url = format!(\"{{}}{}\", self.base_url);\n", url_path));
    
    // Generate request
    method_code.push_str(&format!("        let response = self.client.{}(url)\n", method.to_lowercase()));
    method_code.push_str("            .send()\n");
    method_code.push_str("            .await?;\n");
    method_code.push_str("        response.text().await\n");
    method_code.push_str("    }\n\n");
    
    Ok(method_code)
}

/// Generate method name from path and HTTP method
fn generate_method_name(path: &str, method: &str) -> String {
    let clean_path = path.trim_start_matches('/');
    let path_parts: Vec<&str> = clean_path.split('/').collect();
    
    let mut method_name = method.to_lowercase();
    
    for part in path_parts {
        if !part.is_empty() && !part.starts_with('{') {
            let capitalized = capitalize_first_letter(part);
            method_name.push_str(&capitalized);
        }
    }
    
    method_name
}

/// Convert path parameters to format string
fn convert_path_params(path: &str) -> String {
    let mut result = path.to_string();
    
    // Replace {param} with {}
    while let Some(start) = result.find('{') {
        if let Some(end) = result[start..].find('}') {
            result.replace_range(start..start+end+1, "{}");
        } else {
            break;
        }
    }
    
    result
}

/// Capitalize first letter of a string
fn capitalize_first_letter(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// Map OpenAPI schema to Rust type
fn map_schema_to_rust_type(schema: &Option<crate::openapi::Schema>) -> String {
    if let Some(schema) = schema {
        if let Some(schema_type) = &schema.schema_type {
            match schema_type.as_str() {
                "string" => "String".to_string(),
                "integer" => "i32".to_string(),
                "number" => "f64".to_string(),
                "boolean" => "bool".to_string(),
                _ => "String".to_string(),
            }
        } else {
            "String".to_string()
        }
    } else {
        "String".to_string()
    }
}

/// Generate model structs from OpenAPI specification
fn generate_models(spec: &OpenApiSpec, output_dir: &str) -> Result<(), SdkError> {
    if let Some(components) = &spec.components {
        if let Some(schemas) = &components.schemas {
            for (name, schema) in schemas {
                let model_code = generate_model(name, schema)?;
                let output_file = format!("{}/{}.rs", output_dir, name.to_lowercase());
                fs::write(output_file, model_code)?;
            }
        }
    }
    Ok(())
}

/// Generate a model struct from schema
fn generate_model(name: &str, schema: &crate::openapi::Schema) -> Result<String, SdkError> {
    let mut code = String::new();
    
    code.push_str(&format!("//! Auto-generated model: {}\n\n", name));
    code.push_str("#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]\n");
    code.push_str(&format!("pub struct {} {{\n", name));
    
    if let Some(properties) = &schema.properties {
        for (prop_name, prop_schema) in properties {
            let rust_type = map_schema_to_rust_type(&Some(prop_schema.clone()));
            code.push_str(&format!("    pub {}: {},\n", prop_name, rust_type));
        }
    }
    
    code.push_str("}\n");
    
    Ok(code)
}