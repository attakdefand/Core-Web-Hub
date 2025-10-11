# Testing

This document provides comprehensive information about testing in Core Web, including testing strategies, tools, and best practices.

## 🧪 Testing Strategy

Core Web follows a comprehensive testing strategy that includes multiple types of tests to ensure quality and reliability:

### Test Types

1. **Unit Tests** - Test individual functions and modules in isolation
2. **Integration Tests** - Test interactions between components and external services
3. **End-to-End Tests** - Test complete user workflows and scenarios
4. **Property-Based Tests** - Test properties and invariants with generated data
5. **Snapshot Tests** - Test output consistency against known good snapshots
6. **Performance Tests** - Test performance and benchmark critical paths
7. **Security Tests** - Test security vulnerabilities and mitigations

### Test Pyramid

```
        ┌─────────────┐
        │  E2E Tests  │ ← Fewer tests, slower execution
        └─────────────┘
        ┌─────────────┐
        │Integration  │
        │    Tests    │
        └─────────────┘
        ┌─────────────┐
        │ Unit Tests  │ ← More tests, faster execution
        └─────────────┘
```

## 🛠️ Testing Tools

### Rust Testing Framework

Core Web uses Rust's built-in testing framework with additional tools:

- **Built-in `#[test]`** - Unit and integration tests
- **Cargo Test Runner** - Execute tests with `cargo test`
- **Test Modules** - Organize tests with `#[cfg(test)]` modules

### External Testing Libraries

- **testcontainers** - Test containers for integration testing
- **proptest** - Property-based testing
- **insta** - Snapshot testing
- **assert_cmd** - Command-line testing
- **predicates** - Assertion predicates
- **criterion** - Benchmarking framework
- **pprof** - CPU and memory profiling

## 🧱 Unit Testing

### Writing Unit Tests

Unit tests are placed in the same file as the code they test, within `#[cfg(test)]` modules:

```rust
// src/lib.rs
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }
}
```

### Running Unit Tests

Run unit tests:

```bash
cargo test
```

Run unit tests for a specific crate:

```bash
cd crates/core-analytics
cargo test
```

Run specific test functions:

```bash
cargo test test_add
```

### Test Organization

Organize tests by functionality:

```rust
#[cfg(test)]
mod tests {
    mod user_management {
        use super::*;

        #[test]
        fn test_create_user() { /* ... */ }
        #[test]
        fn test_update_user() { /* ... */ }
    }

    mod authentication {
        use super::*;

        #[test]
        fn test_login() { /* ... */ }
        #[test]
        fn test_logout() { /* ... */ }
    }
}
```

## 🔗 Integration Testing

### Database Integration Tests

Use testcontainers for database integration tests:

```rust
#[cfg(test)]
mod integration_tests {
    use testcontainers::{clients, images};
    
    #[test]
    fn test_user_repository() {
        let docker = clients::Cli::default();
        let mysql = docker.run(images::mysql::Mysql::default());
        let connection_string = format!(
            "mysql://root:pass@127.0.0.1:{}/test",
            mysql.get_host_port(3306).unwrap()
        );
        
        // Test database operations
    }
}
```

### Service Integration Tests

Test interactions between services:

```rust
#[tokio::test]
async fn test_api_integration() {
    // Start test server
    let server = spawn_test_server().await;
    
    // Make HTTP requests to test server
    let client = reqwest::Client::new();
    let response = client
        .get(&format!("{}/healthz", server.uri()))
        .send()
        .await
        .unwrap();
        
    assert_eq!(response.status(), 200);
}
```

### Running Integration Tests

Run integration tests:

```bash
cargo test --features "integration-tests"
```

## 🔁 Property-Based Testing

Use proptest for property-based testing:

```rust
#[cfg(test)]
mod property_tests {
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_sorting_preserves_length(ref vec in prop::collection::vec(0..100i32, 0..100)) {
            let mut sorted_vec = vec.clone();
            sorted_vec.sort();
            prop_assert_eq!(vec.len(), sorted_vec.len());
        }
    }
}
```

Run property tests:

```bash
cargo test --features "proptest"
```

## 📸 Snapshot Testing

Use insta for snapshot testing:

```rust
#[cfg(test)]
mod snapshot_tests {
    use insta::assert_yaml_snapshot;

    #[test]
    fn test_api_response() {
        let response = get_api_response();
        assert_yaml_snapshot!(response);
    }
}
```

Review snapshot changes:

```bash
cargo insta review
```

## 📊 Performance Testing

### Benchmarking with Criterion

Write benchmarks with Criterion:

```rust
#[cfg(test)]
mod benchmarks {
    use criterion::{black_box, criterion_group, criterion_main, Criterion};

    fn fibonacci(n: u64) -> u64 {
        match n {
            0 => 1,
            1 => 1,
            n => fibonacci(n-1) + fibonacci(n-2),
        }
    }

    fn criterion_benchmark(c: &mut Criterion) {
        c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
    }

    criterion_group!(benches, criterion_benchmark);
    criterion_main!(benches);
}
```

Run benchmarks:

```bash
cargo bench
```

### Profiling with pprof

Enable profiling:

```bash
cargo run --features "pprof"
```

Generate flamegraphs:

```bash
cargo pprof --bench benchmark_name
```

## 🔍 Test Coverage

### Measuring Coverage

Use cargo-tarpaulin for test coverage:

```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

Generate coverage reports:

```bash
# HTML report
cargo tarpaulin --out Html

# XML report for CI
cargo tarpaulin --out Xml

# JSON report
cargo tarpaulin --out Json
```

### Coverage Requirements

Core Web aims for the following coverage targets:

- **Unit Tests**: 80%+ coverage
- **Integration Tests**: 70%+ coverage for critical paths
- **Critical Modules**: 90%+ coverage

## 🧪 Test Execution

### Running All Tests

Run the complete test suite:

```bash
cargo test
```

Run tests with all features:

```bash
cargo test --all-features
```

### Running Tests in Parallel

Run tests in parallel (default):

```bash
cargo test
```

Run tests sequentially:

```bash
cargo test -- --test-threads=1
```

### Running Tests with Specific Features

Run tests with specific features enabled:

```bash
cargo test --features "http3,otel"
```

### Filtering Tests

Run specific test functions:

```bash
cargo test test_user_creation
```

Run tests in a specific module:

```bash
cargo test user_management
```

Run ignored tests:

```bash
cargo test -- --ignored
```

## 🧼 Test Quality

### Test Best Practices

1. **Descriptive Test Names**
   ```rust
   #[test]
   fn test_user_authentication_with_valid_credentials() { /* ... */ }
   ```

2. **Arrange-Act-Assert Pattern**
   ```rust
   #[test]
   fn test_user_creation() {
       // Arrange
       let user_data = create_test_user_data();
       
       // Act
       let result = create_user(user_data);
       
       // Assert
       assert!(result.is_ok());
   }
   ```

3. **Test Isolation**
   ```rust
   #[test]
   fn test_user_creation_does_not_affect_other_users() {
       // Each test should be independent
   }
   ```

4. **Clear Assertions**
   ```rust
   #[test]
   fn test_user_creation_returns_correct_data() {
       let user = create_user(test_data).unwrap();
       assert_eq!(user.name, "John Doe");
       assert_eq!(user.email, "john@example.com");
   }
   ```

### Test Fixtures

Create reusable test fixtures:

```rust
#[cfg(test)]
mod fixtures {
    pub fn create_test_user() -> User {
        User {
            id: Uuid::new_v4(),
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
            created_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    
    #[test]
    fn test_user_processing() {
        let user = create_test_user();
        // Test logic here
    }
}
```

## 🐛 Debugging Tests

### Debug Output

Use println! for debugging in tests:

```rust
#[test]
fn test_with_debug_output() {
    let result = some_function();
    println!("Result: {:?}", result);
    assert!(result.is_ok());
}
```

### Conditional Debugging

Enable debug output with environment variables:

```rust
#[test]
fn test_with_conditional_debug() {
    if std::env::var("DEBUG_TESTS").is_ok() {
        println!("Debug information");
    }
    // Test logic
}
```

### IDE Debugging

Debug tests in your IDE:

1. Set breakpoints in test code
2. Run tests in debug mode
3. Inspect variables and execution flow

## 📈 Continuous Integration

### CI Test Execution

Tests are automatically run in CI for:

- Every pull request
- Every merge to main branch
- Scheduled builds

### Test Reports

CI generates test reports including:

- Test results and durations
- Code coverage reports
- Performance benchmarks
- Security scan results

### Test Matrix

CI runs tests across multiple configurations:

- Different Rust versions (stable, beta)
- Different operating systems (Linux, Windows, macOS)
- Different feature combinations

## 🛡️ Security Testing

### Dependency Scanning

Scan for vulnerable dependencies:

```bash
cargo audit
```

### Security Tests

Run security-focused tests:

```bash
cargo test --features "security-tests"
```

## 📚 Next Steps

To learn more about testing in Core Web:

1. Review the [Contributing](Contributing.md) guide for testing requirements
2. Check the [Development Setup](Development-Setup.md) for running tests
3. Explore the [Performance Testing](#) documentation
4. Learn about [Debugging](#) techniques