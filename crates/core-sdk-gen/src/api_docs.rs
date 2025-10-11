//! API documentation generation

use crate::{error::SdkError, openapi::OpenApiSpec};
use std::fs;

/// Generate comprehensive API documentation
pub fn generate_api_docs(
    openapi_spec_path: &str,
    output_dir: &str,
) -> Result<(), SdkError> {
    // Read the OpenAPI specification
    let spec_content = fs::read_to_string(openapi_spec_path)?;
    let spec: OpenApiSpec = crate::openapi::parse_openapi_spec(&spec_content)?;
    
    // Create output directory if it doesn't exist
    fs::create_dir_all(output_dir)?;
    
    // Generate HTML documentation
    let html_docs = generate_html_docs(&spec)?;
    let html_file = format!("{}/api_docs.html", output_dir);
    fs::write(html_file, html_docs)?;
    
    // Generate Markdown documentation
    let md_docs = generate_markdown_docs(&spec)?;
    let md_file = format!("{}/api_docs.md", output_dir);
    fs::write(md_file, md_docs)?;
    
    Ok(())
}

/// Generate HTML documentation
fn generate_html_docs(spec: &OpenApiSpec) -> Result<String, SdkError> {
    let mut html = String::new();
    
    // HTML header
    html.push_str("<!DOCTYPE html>\n");
    html.push_str("<html>\n");
    html.push_str("<head>\n");
    html.push_str("    <title>");
    html.push_str(&spec.info.title);
    html.push_str(" API Documentation</title>\n");
    html.push_str("    <meta charset=\"utf-8\">\n");
    html.push_str("    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str("    <style>\n");
    html.push_str("        body { font-family: Arial, sans-serif; margin: 40px; }\n");
    html.push_str("        h1, h2, h3 { color: #333; }\n");
    html.push_str("        .endpoint { margin: 20px 0; padding: 15px; border: 1px solid #ddd; border-radius: 5px; }\n");
    html.push_str("        .method { display: inline-block; padding: 5px 10px; border-radius: 3px; color: white; font-weight: bold; }\n");
    html.push_str("        .get { background-color: #28a745; }\n");
    html.push_str("        .post { background-color: #007bff; }\n");
    html.push_str("        .put { background-color: #ffc107; color: #212529; }\n");
    html.push_str("        .delete { background-color: #dc3545; }\n");
    html.push_str("        .path { font-family: monospace; font-size: 16px; margin: 10px 0; }\n");
    html.push_str("        .response { margin: 10px 0; padding: 10px; background-color: #f8f9fa; border-radius: 3px; }\n");
    html.push_str("    </style>\n");
    html.push_str("</head>\n");
    html.push_str("<body>\n");
    
    // Title and description
    html.push_str("<h1>");
    html.push_str(&spec.info.title);
    html.push_str(" API Documentation</h1>\n");
    
    if let Some(description) = &spec.info.description {
        html.push_str("<p>");
        html.push_str(description);
        html.push_str("</p>\n");
    }
    
    html.push_str("<p><strong>Version:</strong> ");
    html.push_str(&spec.info.version);
    html.push_str("</p>\n");
    
    // Endpoints section
    html.push_str("<h2>Endpoints</h2>\n");
    
    for (path, path_item) in &spec.paths {
        html.push_str("<div class=\"endpoint\">\n");
        html.push_str("<div class=\"path\">");
        html.push_str(path);
        html.push_str("</div>\n");
        
        if let Some(get_op) = &path_item.get {
            html.push_str(&generate_endpoint_html("GET", get_op)?);
        }
        
        if let Some(post_op) = &path_item.post {
            html.push_str(&generate_endpoint_html("POST", post_op)?);
        }
        
        if let Some(put_op) = &path_item.put {
            html.push_str(&generate_endpoint_html("PUT", put_op)?);
        }
        
        if let Some(delete_op) = &path_item.delete {
            html.push_str(&generate_endpoint_html("DELETE", delete_op)?);
        }
        
        html.push_str("</div>\n");
    }
    
    // HTML footer
    html.push_str("</body>\n");
    html.push_str("</html>\n");
    
    Ok(html)
}

/// Generate HTML for an endpoint
fn generate_endpoint_html(method: &str, operation: &crate::openapi::Operation) -> Result<String, SdkError> {
    let mut html = String::new();
    
    html.push_str("<div>\n");
    html.push_str("<span class=\"method ");
    html.push_str(&method.to_lowercase());
    html.push_str("\">");
    html.push_str(method);
    html.push_str("</span>\n");
    
    if let Some(summary) = &operation.summary {
        html.push_str("<h3>");
        html.push_str(summary);
        html.push_str("</h3>\n");
    }
    
    if let Some(description) = &operation.description {
        html.push_str("<p>");
        html.push_str(description);
        html.push_str("</p>\n");
    }
    
    html.push_str("<h4>Responses</h4>\n");
    for (status, response) in &operation.responses {
        html.push_str("<div class=\"response\">\n");
        html.push_str("<strong>");
        html.push_str(status);
        html.push_str(":</strong> ");
        html.push_str(&response.description);
        html.push_str("\n</div>\n");
    }
    
    html.push_str("</div>\n");
    
    Ok(html)
}

/// Generate Markdown documentation
fn generate_markdown_docs(spec: &OpenApiSpec) -> Result<String, SdkError> {
    let mut md = String::new();
    
    // Title
    md.push_str("# ");
    md.push_str(&spec.info.title);
    md.push_str(" API Documentation\n\n");
    
    // Description
    if let Some(description) = &spec.info.description {
        md.push_str(description);
        md.push_str("\n\n");
    }
    
    md.push_str("**Version:** ");
    md.push_str(&spec.info.version);
    md.push_str("\n\n");
    
    // Table of contents
    md.push_str("## Table of Contents\n\n");
    
    for (path, path_item) in &spec.paths {
        if path_item.get.is_some() {
            md.push_str("- [GET ");
            md.push_str(path);
            md.push_str("](#get-");
            let anchor = path.trim_start_matches('/').replace('/', "-");
            md.push_str(&anchor);
            md.push_str(")\n");
        }
        
        if path_item.post.is_some() {
            md.push_str("- [POST ");
            md.push_str(path);
            md.push_str("](#post-");
            let anchor = path.trim_start_matches('/').replace('/', "-");
            md.push_str(&anchor);
            md.push_str(")\n");
        }
        
        if path_item.put.is_some() {
            md.push_str("- [PUT ");
            md.push_str(path);
            md.push_str("](#put-");
            let anchor = path.trim_start_matches('/').replace('/', "-");
            md.push_str(&anchor);
            md.push_str(")\n");
        }
        
        if path_item.delete.is_some() {
            md.push_str("- [DELETE ");
            md.push_str(path);
            md.push_str("](#delete-");
            let anchor = path.trim_start_matches('/').replace('/', "-");
            md.push_str(&anchor);
            md.push_str(")\n");
        }
    }
    
    md.push_str("\n");
    
    // Endpoints
    md.push_str("## Endpoints\n\n");
    
    for (path, path_item) in &spec.paths {
        let anchor_base = path.trim_start_matches('/').replace('/', "-");
        
        if let Some(get_op) = &path_item.get {
            md.push_str(&generate_endpoint_md("GET", path, &anchor_base, get_op)?);
        }
        
        if let Some(post_op) = &path_item.post {
            md.push_str(&generate_endpoint_md("POST", path, &anchor_base, post_op)?);
        }
        
        if let Some(put_op) = &path_item.put {
            md.push_str(&generate_endpoint_md("PUT", path, &anchor_base, put_op)?);
        }
        
        if let Some(delete_op) = &path_item.delete {
            md.push_str(&generate_endpoint_md("DELETE", path, &anchor_base, delete_op)?);
        }
    }
    
    Ok(md)
}

/// Generate Markdown for an endpoint
fn generate_endpoint_md(method: &str, path: &str, anchor_base: &str, operation: &crate::openapi::Operation) -> Result<String, SdkError> {
    let mut md = String::new();
    
    let anchor = format!("{}-{}", method.to_lowercase(), anchor_base);
    
    md.push_str("### ");
    md.push_str(method);
    md.push_str(" ");
    md.push_str(path);
    md.push_str(" {#");
    md.push_str(&anchor);
    md.push_str("}\n\n");
    
    if let Some(summary) = &operation.summary {
        md.push_str("**");
        md.push_str(summary);
        md.push_str("**\n\n");
    }
    
    if let Some(description) = &operation.description {
        md.push_str(description);
        md.push_str("\n\n");
    }
    
    md.push_str("#### Responses\n\n");
    
    for (status, response) in &operation.responses {
        md.push_str("- **");
        md.push_str(status);
        md.push_str("**: ");
        md.push_str(&response.description);
        md.push_str("\n");
    }
    
    md.push_str("\n");
    
    Ok(md)
}