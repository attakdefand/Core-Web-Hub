use std::process::Command;

fn main() {
    // Generate REST SDK
    println!("cargo:rerun-if-changed=../../openapi/core.yaml");
    match Command::new("cargo")
        .args(&["run", "--bin", "sdk-generator", "--", "rest"])
        .status()
    {
        Ok(status) if status.success() => {
            println!("Successfully generated REST SDK");
        }
        Ok(_) => {
            println!("cargo:warning=Failed to generate REST SDK");
        }
        Err(e) => {
            println!("cargo:warning=Failed to execute REST SDK generation: {}", e);
        }
    }

    // Generate gRPC SDK
    println!("cargo:rerun-if-changed=../../proto/core.proto");
    match Command::new("cargo")
        .args(&["run", "--bin", "sdk-generator", "--", "grpc"])
        .status()
    {
        Ok(status) if status.success() => {
            println!("Successfully generated gRPC SDK");
        }
        Ok(_) => {
            println!("cargo:warning=Failed to generate gRPC SDK");
        }
        Err(e) => {
            println!("cargo:warning=Failed to execute gRPC SDK generation: {}", e);
        }
    }

    // Generate API documentation
    match Command::new("cargo")
        .args(&["run", "--bin", "doc-generator"])
        .status()
    {
        Ok(status) if status.success() => {
            println!("Successfully generated API documentation");
        }
        Ok(_) => {
            println!("cargo:warning=Failed to generate API documentation");
        }
        Err(e) => {
            println!("cargo:warning=Failed to execute API documentation generation: {}", e);
        }
    }
}