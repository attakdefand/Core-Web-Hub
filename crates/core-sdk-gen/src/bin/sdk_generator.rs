use core_sdk_gen::{rest_sdk, grpc_sdk, mobile_sdk, error::SdkError};
use std::env;

fn main() -> Result<(), SdkError> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <rest|grpc|mobile> [output_dir]", args[0]);
        std::process::exit(1);
    }
    
    let sdk_type = &args[1];
    let output_dir = args.get(2).map(|s| s.as_str()).unwrap_or("./generated");
    
    match sdk_type.as_str() {
        "rest" => {
            println!("Generating REST SDK...");
            rest_sdk::generate_rest_sdk("./openapi/core.yaml", output_dir)?;
            println!("REST SDK generated successfully in {}", output_dir);
        },
        "grpc" => {
            println!("Generating gRPC SDK...");
            grpc_sdk::generate_grpc_sdk("./proto/core.proto", output_dir)?;
            println!("gRPC SDK generated successfully in {}", output_dir);
        },
        "mobile" => {
            if args.len() < 4 {
                eprintln!("Usage: {} mobile <ios|android> [output_dir]", args[0]);
                std::process::exit(1);
            }
            
            let platform = &args[2];
            let output_dir = args.get(3).map(|s| s.as_str()).unwrap_or("./generated");
            
            match platform.as_str() {
                "ios" => {
                    println!("Generating iOS SDK...");
                    let config = core_sdk_gen::mobile_sdk::MobileSdkConfig {
                        platform: core_sdk_gen::mobile_sdk::MobilePlatform::Ios,
                        output_dir: output_dir.to_string(),
                        package_name: "CoreWebSDK".to_string(),
                        version: "1.0.0".to_string(),
                        options: std::collections::HashMap::new(),
                    };
                    core_sdk_gen::mobile_sdk::ios_sdk::generate_ios_sdk("./openapi/core.yaml", &config)?;
                    println!("iOS SDK generated successfully in {}", output_dir);
                },
                "android" => {
                    println!("Generating Android SDK...");
                    let config = core_sdk_gen::mobile_sdk::MobileSdkConfig {
                        platform: core_sdk_gen::mobile_sdk::MobilePlatform::Android,
                        output_dir: output_dir.to_string(),
                        package_name: "com.coreweb.sdk".to_string(),
                        version: "1.0.0".to_string(),
                        options: std::collections::HashMap::new(),
                    };
                    core_sdk_gen::mobile_sdk::android_sdk::generate_android_sdk("./openapi/core.yaml", &config)?;
                    println!("Android SDK generated successfully in {}", output_dir);
                },
                _ => {
                    eprintln!("Invalid mobile platform. Use 'ios' or 'android'");
                    std::process::exit(1);
                }
            }
        },
        _ => {
            eprintln!("Invalid SDK type. Use 'rest', 'grpc', or 'mobile'");
            std::process::exit(1);
        }
    }
    
    Ok(())
}