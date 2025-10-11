//! Core Code Generation Tools
//!
//! This crate provides functionality for generating code templates and scaffolding for the core-web application.

use anyhow::Result;
use handlebars::Handlebars;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::fs;

/// Code template definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeTemplate {
    pub name: String,
    pub description: String,
    pub template: String,
    pub output_path: String,
}

/// Template context for code generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateContext {
    pub project_name: String,
    pub module_name: String,
    pub struct_name: String,
    pub fields: Vec<FieldDefinition>,
    pub additional_data: HashMap<String, String>,
}

/// Field definition for code generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDefinition {
    pub name: String,
    pub field_type: String,
    pub is_optional: bool,
}

/// Code generator
pub struct CodeGenerator {
    handlebars: Handlebars<'static>,
    templates: HashMap<String, CodeTemplate>,
}

impl CodeGenerator {
    /// Create a new code generator
    pub fn new() -> Self {
        let mut handlebars = Handlebars::new();
        handlebars.set_strict_mode(true);
        
        Self {
            handlebars,
            templates: HashMap::new(),
        }
    }
    
    /// Add a code template
    pub fn add_template(&mut self, template: CodeTemplate) -> Result<()> {
        self.handlebars.register_template_string(&template.name, &template.template)?;
        self.templates.insert(template.name.clone(), template);
        Ok(())
    }
    
    /// Remove a code template
    pub fn remove_template(&mut self, name: &str) -> Option<CodeTemplate> {
        self.templates.remove(name)
    }
    
    /// Generate code from a template
    pub fn generate_code(&self, template_name: &str, context: &TemplateContext) -> Result<String> {
        let template = self.templates.get(template_name)
            .ok_or_else(|| anyhow::anyhow!("Template not found: {}", template_name))?;
            
        let rendered = self.handlebars.render(&template.name, context)?;
        Ok(rendered)
    }
    
    /// Generate code and write to file
    pub async fn generate_code_to_file(&self, template_name: &str, context: &TemplateContext, output_path: Option<&str>) -> Result<()> {
        let code = self.generate_code(template_name, context)?;
        let path = output_path.unwrap_or(&self.templates.get(template_name).unwrap().output_path);
        fs::write(path, code).await?;
        Ok(())
    }
    
    /// List all available templates
    pub fn list_templates(&self) -> Vec<&CodeTemplate> {
        self.templates.values().collect()
    }
    
    /// Get a template by name
    pub fn get_template(&self, name: &str) -> Option<&CodeTemplate> {
        self.templates.get(name)
    }
    
    /// Add built-in templates
    pub fn add_builtin_templates(&mut self) -> Result<()> {
        // Add a basic Rust struct template
        let struct_template = CodeTemplate {
            name: "rust_struct".to_string(),
            description: "Generate a basic Rust struct".to_string(),
            template: r#"#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct {{struct_name}} {
{{#each fields}}
    pub {{name}}: {{#if is_optional}}Option<{{/if}}{{field_type}}{{#if is_optional}}>{{/if}},
{{/each}}
}

impl {{struct_name}} {
    pub fn new({{#each fields}}{{#if @first}}{{else}}, {{/if}}{{name}}: {{#if is_optional}}Option<{{/if}}{{field_type}}{{#if is_optional}}>{{/if}}{{/each}}) -> Self {
        Self {
{{#each fields}}
            {{name}},
{{/each}}
        }
    }
}
"#.to_string(),
            output_path: "{{module_name}}.rs".to_string(),
        };
        
        self.add_template(struct_template)?;
        
        // Add a basic Rust service template
        let service_template = CodeTemplate {
            name: "rust_service".to_string(),
            description: "Generate a basic Rust service".to_string(),
            template: r#"use anyhow::Result;

pub struct {{struct_name}}Service;

impl {{struct_name}}Service {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn create_{{module_name}}(&self, data: {{struct_name}}) -> Result<{{struct_name}}> {
        // Implementation goes here
        Ok(data)
    }
    
    pub async fn get_{{module_name}}(&self, id: &str) -> Result<Option<{{struct_name}}>> {
        // Implementation goes here
        Ok(None)
    }
    
    pub async fn update_{{module_name}}(&self, id: &str, data: {{struct_name}}) -> Result<Option<{{struct_name}}>> {
        // Implementation goes here
        Ok(None)
    }
    
    pub async fn delete_{{module_name}}(&self, id: &str) -> Result<bool> {
        // Implementation goes here
        Ok(false)
    }
}
"#.to_string(),
            output_path: "{{module_name}}_service.rs".to_string(),
        };
        
        self.add_template(service_template)?;
        
        Ok(())
    }
}

impl Default for CodeGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// Generate a complete module with struct and service
pub async fn generate_module(module_name: &str, struct_name: &str, fields: Vec<FieldDefinition>) -> Result<()> {
    let mut generator = CodeGenerator::new();
    generator.add_builtin_templates()?;
    
    let context = TemplateContext {
        project_name: "core-web".to_string(),
        module_name: module_name.to_string(),
        struct_name: struct_name.to_string(),
        fields,
        additional_data: HashMap::new(),
    };
    
    // Generate struct
    generator.generate_code_to_file(
        "rust_struct", 
        &context, 
        Some(&format!("{}.rs", module_name))
    ).await?;
    
    // Generate service
    generator.generate_code_to_file(
        "rust_service", 
        &context, 
        Some(&format!("{}_service.rs", module_name))
    ).await?;
    
    Ok(())
}