//! Protobuf utilities for gRPC SDK generation

// use std::collections::HashMap;

/// Protobuf service definition
#[derive(Debug, Clone)]
pub struct Service {
    pub name: String,
    pub methods: Vec<Method>,
}

/// Protobuf method definition
#[derive(Debug, Clone)]
pub struct Method {
    pub name: String,
    pub input_type: String,
    pub output_type: String,
    pub is_client_streaming: bool,
    pub is_server_streaming: bool,
}

/// Protobuf message definition
#[derive(Debug, Clone)]
pub struct Message {
    pub name: String,
    pub fields: Vec<Field>,
}

/// Protobuf field definition
#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub field_type: FieldType,
    pub number: u32,
    pub label: FieldLabel,
}

/// Protobuf field type
#[derive(Debug, Clone)]
pub enum FieldType {
    String,
    Int32,
    Int64,
    Bool,
    Message(String),
    Enum(String),
    // Add more types as needed
}

/// Protobuf field label
#[derive(Debug, Clone)]
pub enum FieldLabel {
    Optional,
    Required,
    Repeated,
}

/// Protobuf file descriptor
#[derive(Debug, Clone)]
pub struct FileDescriptor {
    pub package: String,
    pub services: Vec<Service>,
    pub messages: Vec<Message>,
    pub enums: Vec<Enum>,
}

/// Protobuf enum definition
#[derive(Debug, Clone)]
pub struct Enum {
    pub name: String,
    pub values: Vec<EnumValue>,
}

/// Protobuf enum value
#[derive(Debug, Clone)]
pub struct EnumValue {
    pub name: String,
    pub number: i32,
}