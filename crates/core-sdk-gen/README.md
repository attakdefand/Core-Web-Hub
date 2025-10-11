# Auto-generated Client SDKs and API Documentation

This crate provides functionality for auto-generating client SDKs for both REST and gRPC APIs, as well as comprehensive API documentation.

## Features

1. **REST Client SDK Generation**: Automatically generates Rust client code from OpenAPI specifications
2. **gRPC Client SDK Generation**: Automatically generates Rust client code from protobuf definitions
3. **API Documentation Generation**: Creates both HTML and Markdown documentation from OpenAPI specifications

## Usage

### As a Library

```rust
use core_sdk_gen::{rest_sdk, grpc_sdk, api_docs};

// Generate REST SDK
rest_sdk::generate_rest_sdk("./openapi/core.yaml", "./generated/rest")?;

// Generate gRPC SDK
grpc_sdk::generate_grpc_sdk("./proto/core.proto", "./generated/grpc")?;

// Generate API documentation
api_docs::generate_api_docs("./openapi/core.yaml", "./docs")?;
```

### As a CLI Tool

```bash
# Generate REST SDK
cargo run --bin sdk-generator -- rest ./generated

# Generate gRPC SDK
cargo run --bin sdk-generator -- grpc ./generated

# Generate API documentation
cargo run --bin doc-generator -- ./docs
```

### As an HTTP Service

The SDK generation functionality is also exposed as HTTP endpoints in the core-web service:

```bash
# Generate SDK
curl -X POST http://localhost:8080/sdk/generate \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"type": "rest", "output_dir": "./sdk"}'

# Generate documentation
curl -X POST http://localhost:8080/docs/generate \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"output_dir": "./docs"}'
```

## Generated Output

### REST SDK
The REST SDK generation creates:
- A client struct with methods for each API endpoint
- Model structs for request/response objects
- Proper error handling

### gRPC SDK
The gRPC SDK generation creates:
- Client structs with methods for each service RPC
- Proper type definitions for messages
- Async/await support

### API Documentation
The API documentation generation creates:
- HTML documentation with interactive elements
- Markdown documentation for easy integration
- Complete endpoint descriptions with examples

## Testing

Run the tests with:

```bash
cargo test -p core-sdk-gen
```