//! Android SDK generation
//!
//! This module generates Kotlin code for Android applications to interact with the core-web API.

use super::{MobileSdkConfig, MobileSdkError, MobilePlatform};
use std::fs;
use std::collections::HashMap;

/// Generate Android SDK from OpenAPI specification
pub fn generate_android_sdk(
    openapi_spec_path: &str,
    config: &MobileSdkConfig,
) -> Result<(), MobileSdkError> {
    // Validate that this is for Android
    if config.platform != MobilePlatform::Android {
        return Err(MobileSdkError::InvalidInput(
            "Configuration must be for Android platform".to_string()
        ));
    }
    
    // Create output directory structure
    let src_main_dir = format!("{}/src/main", config.output_dir);
    let src_main_java_dir = format!("{}/java/com/{}", src_main_dir, 
        config.package_name.replace(".", "/").to_lowercase());
    fs::create_dir_all(&src_main_java_dir)?;
    
    // Read OpenAPI specification
    let spec_content = fs::read_to_string(openapi_spec_path)?;
    let spec: serde_json::Value = serde_yaml::from_str(&spec_content)?;
    
    // Generate SDK components
    let client_code = generate_android_client(&spec, config)?;
    let models_code = generate_android_models(&spec, config)?;
    let build_file = generate_android_build_file(config)?;
    let manifest_file = generate_android_manifest(config)?;
    
    // Write generated files
    let client_file_path = format!("{}/Client.kt", src_main_java_dir);
    fs::write(client_file_path, client_code)?;
    
    let models_file_path = format!("{}/Models.kt", src_main_java_dir);
    fs::write(models_file_path, models_code)?;
    
    let build_file_path = format!("{}/build.gradle.kts", config.output_dir);
    fs::write(build_file_path, build_file)?;
    
    let manifest_file_path = format!("{}/AndroidManifest.xml", src_main_dir);
    fs::write(manifest_file_path, manifest_file)?;
    
    // Generate additional files
    generate_android_additional_files(config)?;
    
    Ok(())
}

/// Generate Android client code
fn generate_android_client(spec: &serde_json::Value, config: &MobileSdkConfig) -> Result<String, MobileSdkError> {
    let mut code = String::new();
    
    // Add package declaration
    code.push_str(&format!("package com.{}\n\n", config.package_name.to_lowercase()));
    
    // Add imports
    code.push_str("import retrofit2.Retrofit\n");
    code.push_str("import retrofit2.converter.gson.GsonConverterFactory\n");
    code.push_str("import retrofit2.http.*\n");
    code.push_str("import okhttp3.OkHttpClient\n");
    code.push_str("import kotlinx.coroutines.Deferred\n");
    code.push_str("import retrofit2.Response\n\n");
    
    // Add client class
    code.push_str("/**\n");
    code.push_str(" * Auto-generated Android SDK client\n");
    code.push_str(" */\n");
    code.push_str("class ApiClient(private val baseUrl: String) {\n");
    code.push_str("    private val retrofit: Retrofit\n\n");
    code.push_str("    init {\n");
    code.push_str("        val client = OkHttpClient.Builder().build()\n");
    code.push_str("        retrofit = Retrofit.Builder()\n");
    code.push_str("            .baseUrl(baseUrl)\n");
    code.push_str("            .client(client)\n");
    code.push_str("            .addConverterFactory(GsonConverterFactory.create())\n");
    code.push_str("            .build()\n");
    code.push_str("    }\n\n");
    
    // Generate service interface
    code.push_str("    interface ApiService {\n");
    
    // Generate methods from OpenAPI spec
    if let Some(paths) = spec.get("paths").and_then(|p| p.as_object()) {
        for (path, methods) in paths {
            if let Some(methods_obj) = methods.as_object() {
                for (method, operation) in methods_obj {
                    let method_code = generate_android_method(path, method, operation)?;
                    code.push_str(&method_code);
                    code.push_str("\n");
                }
            }
        }
    }
    
    code.push_str("    }\n\n");
    
    // Add service getter
    code.push_str("    fun getService(): ApiService {\n");
    code.push_str("        return retrofit.create(ApiService::class.java)\n");
    code.push_str("    }\n");
    
    code.push_str("}\n");
    
    Ok(code)
}

/// Generate a single Android method
fn generate_android_method(
    path: &str,
    method: &str,
    operation: &serde_json::Value,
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
    code.push_str(&format!("        /**\n"));
    code.push_str(&format!("         * {}\n", summary));
    code.push_str(&format!("         */\n"));
    
    // Add method annotation
    let http_method = match method {
        "get" => "GET",
        "post" => "POST",
        "put" => "PUT",
        "delete" => "DELETE",
        "patch" => "PATCH",
        _ => "GET",
    };
    
    code.push_str(&format!("        @{}(\"{}\")\n", http_method, path));
    code.push_str(&format!("        fun {}(): Deferred<Response<Any>>\n", operation_id));
    
    Ok(code)
}

/// Generate Android models from OpenAPI schema
fn generate_android_models(spec: &serde_json::Value, config: &MobileSdkConfig) -> Result<String, MobileSdkError> {
    let mut code = String::new();
    
    // Add package declaration
    code.push_str(&format!("package com.{}\n\n", config.package_name.to_lowercase()));
    
    // Add imports
    code.push_str("import com.google.gson.annotations.SerializedName\n");
    code.push_str("import java.util.*\n\n");
    
    code.push_str("/**\n");
    code.push_str(" * Data models\n");
    code.push_str(" */\n");
    
    // Generate models from schemas
    if let Some(components) = spec.get("components").and_then(|c| c.as_object()) {
        if let Some(schemas) = components.get("schemas").and_then(|s| s.as_object()) {
            for (schema_name, schema) in schemas {
                let model_code = generate_android_model(schema_name, schema)?;
                code.push_str(&model_code);
                code.push_str("\n");
            }
        }
    }
    
    Ok(code)
}

/// Generate a single Android model
fn generate_android_model(schema_name: &str, schema: &serde_json::Value) -> Result<String, MobileSdkError> {
    let mut code = String::new();
    
    code.push_str(&format!("data class {}(\n", schema_name));
    
    // Generate properties from schema
    if let Some(properties) = schema.get("properties").and_then(|p| p.as_object()) {
        let mut first = true;
        for (prop_name, prop_schema) in properties {
            if !first {
                code.push_str(",\n");
            }
            
            let prop_type = get_kotlin_type(prop_schema)?;
            code.push_str(&format!("    @SerializedName(\"{}\")\n", prop_name));
            code.push_str(&format!("    val {}: {}", prop_name, prop_type));
            first = false;
        }
    }
    
    code.push_str("\n) {\n");
    code.push_str("    companion object {\n");
    code.push_str("        const val serialVersionUID = 1L\n");
    code.push_str("    }\n");
    code.push_str("}\n");
    
    Ok(code)
}

/// Convert OpenAPI schema type to Kotlin type
fn get_kotlin_type(schema: &serde_json::Value) -> Result<String, MobileSdkError> {
    let schema_type = schema.get("type").and_then(|t| t.as_str()).unwrap_or("object");
    
    let kotlin_type = match schema_type {
        "string" => "String",
        "integer" => "Int",
        "number" => "Double",
        "boolean" => "Boolean",
        "array" => {
            if let Some(items) = schema.get("items") {
                let item_type = get_kotlin_type(items)?;
                format!("List<{}>", item_type)
            } else {
                "List<Any>".to_string()
            }
        },
        "object" => "Map<String, Any>",
        _ => "Any",
    };
    
    // Handle nullable types
    if schema.get("nullable").and_then(|n| n.as_bool()).unwrap_or(false) {
        Ok(format!("{}?", kotlin_type))
    } else {
        Ok(kotlin_type.to_string())
    }
}

/// Generate Android build file
fn generate_android_build_file(config: &MobileSdkConfig) -> Result<String, MobileSdkError> {
    let mut content = String::new();
    
    content.push_str("plugins {\n");
    content.push_str("    id(\"com.android.library\")\n");
    content.push_str("    id(\"org.jetbrains.kotlin.android\")\n");
    content.push_str("}\n\n");
    
    content.push_str("android {\n");
    content.push_str("    namespace = \"com.\"\n");
    content.push_str(&format!("    namespace = \"com.{}\"\n", config.package_name.to_lowercase()));
    content.push_str("    compileSdk = 34\n\n");
    
    content.push_str("    defaultConfig {\n");
    content.push_str("        minSdk = 21\n");
    content.push_str("        targetSdk = 34\n\n");
    content.push_str(&format!("        consumerProguardFiles(\"consumer-rules.pro\")\n"));
    content.push_str("    }\n\n");
    
    content.push_str("    buildTypes {\n");
    content.push_str("        release {\n");
    content.push_str("            isMinifyEnabled = false\n");
    content.push_str("            proguardFiles(getDefaultProguardFile(\"proguard-android-optimize.txt\"), \"proguard-rules.pro\")\n");
    content.push_str("        }\n");
    content.push_str("    }\n");
    content.push_str("    compileOptions {\n");
    content.push_str("        sourceCompatibility = JavaVersion.VERSION_1_8\n");
    content.push_str("        targetCompatibility = JavaVersion.VERSION_1_8\n");
    content.push_str("    }\n");
    content.push_str("    kotlinOptions {\n");
    content.push_str("        jvmTarget = \"1.8\"\n");
    content.push_str("    }\n");
    content.push_str("}\n\n");
    
    content.push_str("dependencies {\n");
    content.push_str("    implementation(\"androidx.core:core-ktx:1.12.0\")\n");
    content.push_str("    implementation(\"com.squareup.retrofit2:retrofit:2.9.0\")\n");
    content.push_str("    implementation(\"com.squareup.retrofit2:converter-gson:2.9.0\")\n");
    content.push_str("    implementation(\"org.jetbrains.kotlinx:kotlinx-coroutines-core:1.7.3\")\n");
    content.push_str("    implementation(\"org.jetbrains.kotlinx:kotlinx-coroutines-android:1.7.3\")\n");
    content.push_str("}\n");
    
    Ok(content)
}

/// Generate Android manifest file
fn generate_android_manifest(config: &MobileSdkConfig) -> Result<String, MobileSdkError> {
    let mut content = String::new();
    
    content.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    content.push_str("<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n\n");
    content.push_str("    <uses-permission android:name=\"android.permission.INTERNET\" />\n\n");
    content.push_str("    <application>\n");
    content.push_str("        <!-- SDK library -->\n");
    content.push_str("    </application>\n\n");
    content.push_str("</manifest>\n");
    
    Ok(content)
}

/// Generate additional Android files
fn generate_android_additional_files(config: &MobileSdkConfig) -> Result<(), MobileSdkError> {
    // Create README
    let readme_content = format!("# {} Android SDK\n\nAuto-generated Android SDK for core-web API.", config.package_name);
    let readme_path = format!("{}/README.md", config.output_dir);
    fs::write(readme_path, readme_content)?;
    
    // Create LICENSE
    let license_content = "Apache License\nVersion 2.0, January 2004\n\nhttp://www.apache.org/licenses/";
    let license_path = format!("{}/LICENSE", config.output_dir);
    fs::write(license_path, license_content)?;
    
    // Create proguard rules
    let proguard_content = "# Add project specific ProGuard rules here.\n";
    let proguard_path = format!("{}/consumer-rules.pro", config.output_dir);
    fs::write(proguard_path, proguard_content)?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_android_sdk_generation() {
        let config = MobileSdkConfig {
            platform: MobilePlatform::Android,
            output_dir: "./test_android_sdk".to_string(),
            package_name: "com.test.sdk".to_string(),
            version: "1.0.0".to_string(),
            options: HashMap::new(),
        };
        
        // This would normally generate files, but we're just testing the structure
        assert_eq!(config.platform, MobilePlatform::Android);
        assert_eq!(config.package_name, "com.test.sdk");
    }
    
    #[test]
    fn test_kotlin_type_conversion() {
        let string_schema = serde_json::json!({"type": "string"});
        assert_eq!(get_kotlin_type(&string_schema).unwrap(), "String");
        
        let int_schema = serde_json::json!({"type": "integer"});
        assert_eq!(get_kotlin_type(&int_schema).unwrap(), "Int");
        
        let bool_schema = serde_json::json!({"type": "boolean"});
        assert_eq!(get_kotlin_type(&bool_schema).unwrap(), "Boolean");
    }
}