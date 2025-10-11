fn main() {
    // Only compile protobufs if protoc is available
    if std::process::Command::new("protoc").arg("--version").output().is_ok() {
        tonic_build::compile_protos("../proto/core.proto").unwrap();
    } else {
        // If protoc is not available, just print a warning
        println!("cargo:warning=protoc not found, skipping protobuf compilation");
    }
}
