# Database Integration

Core Web provides seamless integration with multiple database systems, offering a unified interface for data access while leveraging the strengths of each database technology.

## 🗄️ Supported Databases

### MySQL
Primary relational database for transactional data:
- **Purpose**: User accounts, business logic, relationships
- **ORM**: SQLx for type-safe queries
- **Features**: ACID compliance, transactions, foreign keys

### Redis
In-memory data structure store:
- **Purpose**: Caching, session storage, pub/sub messaging
- **Client**: redis-rs crate
- **Features**: High-performance key-value store, pub/sub, Lua scripting

### MongoDB
Document-based NoSQL database:
- **Purpose**: Flexible schema data, logs, unstructured content
- **Driver**: Official MongoDB Rust driver
- **Features**: Dynamic schemas, horizontal scaling, aggregation pipeline

### ClickHouse
Columnar analytics database:
- **Purpose**: Analytics, reporting, time-series data
- **Driver**: clickhouse-rs crate
- **Features**: Fast analytical queries, columnar storage, data compression

## 🏗️ Architecture

### Database Abstraction Layer
Core Web uses a database abstraction layer that provides:

- **Unified interface**: Consistent API across database types
- **Connection pooling**: Efficient resource management
- **Health monitoring**: Automatic health checks and failover
- **Metrics collection**: Performance and usage metrics

### Multi-Tenancy Support
- **Database-per-tenant**: Isolated data storage
- **Schema-per-tenant**: Shared database with isolated schemas
- **Row-level security**: Shared tables with access controls

## 🔧 Configuration

### Environment Variables
```env
# MySQL Configuration
DATABASE_URL=mysql://user:password@localhost:3306/coreweb

# Redis Configuration
REDIS_URL=redis://localhost:6379

# MongoDB Configuration
MONGODB_URL=mongodb://localhost:27017/coreweb

# ClickHouse Configuration
CLICKHOUSE_URL=http://localhost:8123
```

### Configuration Files
```yaml
# config/database.yaml
mysql:
  host: localhost
  port: 3306
  database: coreweb
  username: user
  password: password
  pool_size: 10
  connection_timeout: 30

redis:
  url: redis://localhost:6379
  pool_size: 20
  ttl: 3600

mongodb:
  url: mongodb://localhost:27017
  database: coreweb
  pool_size: 5

clickhouse:
  url: http://localhost:8123
  database: coreweb
  username: user
  password: password
```

## 🛠️ Usage Examples

### MySQL with SQLx
```rust
use sqlx::mysql::MySqlPool;
use serde::{Deserialize, Serialize};

#[derive(sqlx::FromRow, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn find_user(pool: &MySqlPool, user_id: i64) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(pool)
        .await
}

pub async fn create_user(pool: &MySqlPool, user: &User) -> Result<i64, sqlx::Error> {
    let result = sqlx::query("INSERT INTO users (email, name, created_at) VALUES (?, ?, ?)")
        .bind(&user.email)
        .bind(&user.name)
        .bind(user.created_at)
        .execute(pool)
        .await?;
    
    Ok(result.last_insert_id())
}
```

### Redis with redis-rs
```rust
use redis::{AsyncCommands, RedisResult};

pub async fn cache_user(
    redis: &mut redis::aio::Connection,
    user_id: i64,
    user: &User
) -> RedisResult<()> {
    let key = format!("user:{}", user_id);
    let value = serde_json::to_string(user)?;
    redis.set_ex(&key, value, 3600).await?; // Cache for 1 hour
    Ok(())
}

pub async fn get_cached_user(
    redis: &mut redis::aio::Connection,
    user_id: i64
) -> RedisResult<Option<User>> {
    let key = format!("user:{}", user_id);
    let value: Option<String> = redis.get(&key).await?;
    
    match value {
        Some(json) => {
            let user: User = serde_json::from_str(&json)?;
            Ok(Some(user))
        }
        None => Ok(None)
    }
}
```

### MongoDB with Official Driver
```rust
use mongodb::{Client, Collection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Product {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<bson::oid::ObjectId>,
    pub name: String,
    pub description: String,
    pub price: f64,
    pub tags: Vec<String>,
    pub metadata: std::collections::HashMap<String, String>,
}

pub async fn find_products_by_tag(
    client: &Client,
    tag: &str
) -> Result<Vec<Product>, mongodb::error::Error> {
    let collection: Collection<Product> = client
        .database("coreweb")
        .collection("products");
    
    let filter = doc! { "tags": tag };
    let mut cursor = collection.find(filter, None).await?;
    
    let mut products = Vec::new();
    while let Some(product) = cursor.try_next().await? {
        products.push(product);
    }
    
    Ok(products)
}
```

### ClickHouse Analytics
```rust
use clickhouse::Client;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct PageView {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub user_id: u64,
    pub page_url: String,
    pub referrer: Option<String>,
    pub user_agent: String,
    pub ip_address: String,
}

pub async fn insert_page_view(
    client: &Client,
    page_view: &PageView
) -> Result<(), clickhouse::error::Error> {
    let mut insert = client.insert("page_views")?;
    insert.write(page_view).await?;
    insert.end().await
}

pub async fn get_page_views_by_url(
    client: &Client,
    url: &str,
    start_time: chrono::DateTime<chrono::Utc>,
    end_time: chrono::DateTime<chrono::Utc>
) -> Result<Vec<PageView>, clickhouse::error::Error> {
    let query = client
        .query("SELECT * FROM page_views WHERE page_url = ? AND timestamp BETWEEN ? AND ?")
        .bind(url)
        .bind(start_time)
        .bind(end_time);
    
    let results: Vec<PageView> = query.fetch_all().await?;
    Ok(results)
}
```

## 🔒 Security Features

### Connection Security
- **TLS/SSL**: Encrypted database connections
- **Certificate validation**: Secure certificate verification
- **Authentication**: Strong authentication mechanisms

### Data Protection
- **Encryption at rest**: Data encryption for sensitive information
- **Field-level encryption**: Selective encryption of specific fields
- **Access controls**: Role-based and attribute-based access controls

### Query Safety
- **SQL injection prevention**: Parameterized queries
- **Input validation**: Strict input validation and sanitization
- **Query timeouts**: Prevent resource exhaustion

## ⚡ Performance Optimization

### Connection Pooling
```rust
// MySQL connection pool configuration
let pool = MySqlPoolOptions::new()
    .max_connections(10)
    .min_connections(2)
    .acquire_timeout(Duration::from_secs(30))
    .idle_timeout(Duration::from_secs(600))
    .max_lifetime(Duration::from_secs(1800))
    .connect(&database_url)
    .await?;
```

### Query Optimization
- **Indexes**: Proper indexing strategy
- **Query planning**: Analyze and optimize query execution plans
- **Batch operations**: Reduce round-trips with batch operations
- **Caching**: Layered caching strategy

### Read Replicas
```rust
// Load balancing between primary and replica databases
pub struct DatabaseRouter {
    primary: MySqlPool,
    replicas: Vec<MySqlPool>,
}

impl DatabaseRouter {
    pub async fn read_pool(&self) -> &MySqlPool {
        // Round-robin or load-based selection
        &self.replicas[0]
    }
    
    pub fn write_pool(&self) -> &MySqlPool {
        &self.primary
    }
}
```

## 📊 Monitoring & Observability

### Metrics Collection
- **Connection pool metrics**: Pool usage, connection times
- **Query performance**: Execution times, throughput
- **Error rates**: Failed queries, connection errors
- **Resource usage**: Memory, CPU consumption

### Health Checks
```rust
pub async fn health_check(pool: &MySqlPool) -> Result<bool, sqlx::Error> {
    sqlx::query("SELECT 1")
        .execute(pool)
        .await
        .map(|_| true)
}
```

### Tracing
- **Query tracing**: Distributed tracing for database operations
- **Error tracing**: Detailed error context and stack traces
- **Performance tracing**: Query execution time analysis

## 🛠️ Migration & Schema Management

### Database Migrations
Using SQLx migrations:
```bash
# Create a new migration
sqlx migrate add create_users_table

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert
```

### Migration File Example
```sql
-- migrations/20231012120000_create_users_table.sql
CREATE TABLE users (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    email VARCHAR(255) NOT NULL UNIQUE,
    name VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX idx_email (email),
    INDEX idx_created_at (created_at)
);

-- +migrate Down
DROP TABLE users;
```

## 📚 Related Documentation

- [Configuration Guide](Configuration.md) - Database configuration options
- [Security Guide](Security.md) - Database security best practices
- [Monitoring Guide](Monitoring.md) - Database observability setup
- [Development Setup](Development-Setup.md) - Setting up database for development

## 🆘 Troubleshooting

Common database issues and solutions:

1. **Connection timeouts**
   - Increase connection timeout settings
   - Check network connectivity
   - Review database server resources

2. **Deadlock errors**
   - Analyze query execution order
   - Implement retry logic with exponential backoff
   - Review transaction isolation levels

3. **Performance bottlenecks**
   - Analyze slow query logs
   - Review indexing strategy
   - Check connection pool settings

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).