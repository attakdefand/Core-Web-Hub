# Code Style

This document outlines the code style guidelines for the Core Web project. Following these guidelines ensures consistency and maintainability across the codebase.

## 📝 General Principles

### Readability First

Code is read more often than it is written. Prioritize readability and clarity over cleverness or brevity.

### Consistency

Follow established patterns and conventions within the codebase. When in doubt, look at existing code for guidance.

### Explicit Over Implicit

Prefer explicit code over implicit behavior. Make intentions clear through naming and structure.

## 🦀 Rust Style Guidelines

Core Web follows the official [Rust Style Guide](https://rust-lang.github.io/api-guidelines/) with some project-specific additions.

### Formatting

We use `rustfmt` for automatic formatting. All code must pass `cargo fmt` before being committed.

Run the formatter:
```bash
cargo fmt
```

Check formatting without making changes:
```bash
cargo fmt -- --check
```

### Naming Conventions

#### Variables and Functions
- Use `snake_case` for variables, functions, and modules
- Use descriptive names that convey purpose
- Avoid abbreviations unless they are widely understood

```rust
// Good
let user_count = 42;
fn calculate_total_price(items: &[Item]) -> f64 { /* ... */ }

// Avoid
let uc = 42;
fn calc(items: &[Item]) -> f64 { /* ... */ }
```

#### Structs and Enums
- Use `PascalCase` for struct and enum names
- Use `PascalCase` for enum variants

```rust
struct UserProfile {
    name: String,
    email: String,
}

enum HttpStatus {
    Ok,
    NotFound,
    InternalServerError,
}
```

#### Constants
- Use `SCREAMING_SNAKE_CASE` for constants

```rust
const MAX_RETRY_ATTEMPTS: u32 = 3;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
```

#### Traits
- Use `PascalCase` for trait names

```rust
trait DataProcessor {
    fn process(&self, data: Data) -> Result<ProcessedData, Error>;
}
```

### Imports

#### Grouping
Group imports in the following order:
1. Standard library
2. External crates
3. Local modules

```rust
use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tracing::info;

use crate::models::User;
use crate::utils::validate_email;
```

#### Ordering
Within each group, order imports alphabetically.

#### Visibility
Use explicit visibility modifiers:

```rust
pub struct PublicStruct { /* ... */ }
pub(crate) struct CratePrivateStruct { /* ... */ }
struct PrivateStruct { /* ... */ }
```

### Functions

#### Parameters
- Limit function parameters to 5 or fewer when possible
- Use structs to group related parameters

```rust
// Good
struct CreateUserParams {
    name: String,
    email: String,
    password: String,
}

fn create_user(params: CreateUserParams) -> Result<User, Error> { /* ... */ }

// Avoid for many parameters
fn create_user(name: String, email: String, password: String, /* ... */) -> Result<User, Error> { /* ... */ }
```

#### Return Types
- Use `Result<T, E>` for fallible operations
- Use `Option<T>` for optional values
- Create custom error types for complex error scenarios

```rust
pub fn find_user(id: UserId) -> Result<Option<User>, DatabaseError> {
    // Implementation
}
```

### Error Handling

#### Error Types
- Create specific error types for each module
- Implement `std::error::Error` for custom error types
- Use `thiserror` for defining error enums

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UserServiceError {
    #[error("User not found: {0}")]
    UserNotFound(UserId),
    
    #[error("Invalid email format: {0}")]
    InvalidEmail(String),
    
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}
```

#### Error Propagation
- Use the `?` operator for error propagation
- Avoid manual error handling when possible

```rust
// Good
fn process_user(id: UserId) -> Result<(), UserServiceError> {
    let user = self.find_user(id)?.ok_or(UserServiceError::UserNotFound(id))?;
    self.validate_user(&user)?;
    self.update_user(&user)?;
    Ok(())
}

// Avoid
fn process_user(id: UserId) -> Result<(), UserServiceError> {
    match self.find_user(id) {
        Ok(Some(user)) => {
            match self.validate_user(&user) {
                Ok(_) => {
                    match self.update_user(&user) {
                        Ok(_) => Ok(()),
                        Err(e) => Err(UserServiceError::DatabaseError(e)),
                    }
                }
                Err(e) => Err(e),
            }
        }
        Ok(None) => Err(UserServiceError::UserNotFound(id)),
        Err(e) => Err(UserServiceError::DatabaseError(e)),
    }
}
```

### Documentation

#### Module Documentation
Every module should have documentation explaining its purpose:

```rust
//! User management module
//!
//! This module provides functionality for creating, updating, and managing users.
//! It handles authentication, authorization, and user data persistence.

// Module contents...
```

#### Function Documentation
Public functions should have documentation comments:

```rust
/// Creates a new user with the provided parameters.
///
/// This function validates the user data, hashes the password, and stores
/// the user in the database. It returns the created user with a generated ID.
///
/// # Arguments
///
/// * `params` - The parameters for creating the user
///
/// # Returns
///
/// Returns the created user on success, or a `UserServiceError` on failure.
///
/// # Examples
///
/// ```
/// let params = CreateUserParams {
///     name: "John Doe".to_string(),
///     email: "john@example.com".to_string(),
///     password: "password123".to_string(),
/// };
/// let user = create_user(params)?;
/// ```
pub fn create_user(params: CreateUserParams) -> Result<User, UserServiceError> {
    // Implementation
}
```

#### Struct and Enum Documentation
Document all public structs and enums:

```rust
/// Represents a user in the system.
///
/// Users have a unique ID, name, email, and other profile information.
/// They can authenticate and have various permissions based on their roles.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    /// Unique identifier for the user
    pub id: UserId,
    
    /// User's full name
    pub name: String,
    
    /// User's email address
    pub email: String,
    
    /// Timestamp when the user was created
    pub created_at: DateTime<Utc>,
}
```

### Testing

#### Test Organization
- Place unit tests in the same file as the code they test
- Place integration tests in the `tests/` directory
- Use descriptive test function names

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_user_with_valid_data_returns_user() {
        // Test implementation
    }

    #[test]
    fn test_create_user_with_invalid_email_returns_error() {
        // Test implementation
    }
}
```

#### Test Documentation
Document complex test scenarios:

```rust
/// Tests that user creation fails when the email is already in use.
///
/// This test verifies that the system properly checks for duplicate emails
/// and returns an appropriate error without creating a duplicate user.
#[test]
fn test_create_user_with_duplicate_email_returns_error() {
    // Test implementation
}
```

## 📦 Project Structure

### Module Organization
- Organize code into logical modules
- Keep modules focused on single responsibilities
- Use submodules for complex functionality

```
src/
├── models/
│   ├── user.rs
│   ├── order.rs
│   └── mod.rs
├── services/
│   ├── user_service.rs
│   ├── order_service.rs
│   └── mod.rs
├── utils/
│   ├── validation.rs
│   ├── formatting.rs
│   └── mod.rs
└── lib.rs
```

### Crate Organization
- Each crate should have a single, well-defined purpose
- Use `lib.rs` to export public APIs
- Keep internal implementation details private

```rust
// lib.rs
//! Core analytics functionality
//!
//! This crate provides analytics and reporting capabilities.

pub mod data_points;
pub mod reports;
pub mod dashboards;

// Re-export commonly used types
pub use reports::ReportGenerator;
pub use dashboards::DashboardManager;
```

## 🔄 Code Patterns

### Builder Pattern
Use the builder pattern for complex object construction:

```rust
pub struct UserBuilder {
    name: Option<String>,
    email: Option<String>,
    password: Option<String>,
}

impl UserBuilder {
    pub fn new() -> Self {
        Self {
            name: None,
            email: None,
            password: None,
        }
    }

    pub fn name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    pub fn email(mut self, email: String) -> Self {
        self.email = Some(email);
        self
    }

    pub fn build(self) -> Result<User, ValidationError> {
        // Validation and construction logic
    }
}
```

### Newtype Pattern
Use the newtype pattern for type safety:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}
```

### Extension Traits
Use extension traits to add functionality to existing types:

```rust
pub trait StringExt {
    fn is_valid_email(&self) -> bool;
    fn to_title_case(&self) -> String;
}

impl StringExt for str {
    fn is_valid_email(&self) -> bool {
        // Email validation logic
    }

    fn to_title_case(&self) -> String {
        // Title case conversion logic
    }
}
```

## 🛠️ Tooling

### Linting
Use Clippy for additional linting:

```bash
cargo clippy --all-targets --all-features
```

Fix Clippy suggestions:
```bash
cargo clippy --all-targets --all-features --fix
```

### Pre-commit Hooks
Set up pre-commit hooks to automatically format and lint code:

```bash
# Install pre-commit
pip install pre-commit

# Install git hooks
pre-commit install
```

.pre-commit-config.yaml:
```yaml
repos:
  - repo: https://github.com/doublify/pre-commit-rust
    rev: v1.0
    hooks:
      - id: fmt
      - id: clippy
```

### IDE Configuration

#### VS Code
Recommended extensions:
- rust-analyzer
- Even Better TOML
- crates

Settings:
```json
{
    "rust-analyzer.checkOnSave.command": "clippy",
    "editor.formatOnSave": true,
    "[rust]": {
        "editor.defaultFormatter": "rust-lang.rust-analyzer"
    }
}
```

#### IntelliJ IDEA
- Install the Rust plugin
- Configure Rust toolchain
- Enable Cargo check on file save

## 📊 Code Quality Metrics

### Cyclomatic Complexity
- Keep functions with cyclomatic complexity under 10
- Refactor complex functions into smaller, more manageable pieces

### Function Length
- Keep functions under 50 lines when possible
- Break down long functions into logical components

### Module Size
- Keep modules under 500 lines
- Split large modules into submodules

## 📚 Next Steps

To learn more about code style in Core Web:

1. Review the [Contributing](Contributing.md) guide for code quality requirements
2. Check the [Development Setup](Development-Setup.md) for tooling setup
3. Explore the [Testing](Testing.md) documentation for test writing guidelines
4. Read the official [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)