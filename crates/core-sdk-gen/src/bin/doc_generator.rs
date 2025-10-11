use core_sdk_gen::{api_docs, error::SdkError};
use std::env;

fn main() -> Result<(), SdkError> {
    let args: Vec<String> = env::args().collect();
    
    let output_dir = args.get(1).map(|s| s.as_str()).unwrap_or("./docs");
    
    println!("Generating API documentation...");
    api_docs::generate_api_docs("./openapi/core.yaml", output_dir)?;
    println!("API documentation generated successfully in {}", output_dir);
    
    Ok(())
}