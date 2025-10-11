# API Reference

This document provides a comprehensive reference for all API endpoints available in Core Web, including REST, GraphQL, and gRPC interfaces.

## 🌐 REST API

The REST API is available at `http://localhost:8080/api/v1/` by default.

### Health and Monitoring Endpoints

#### `GET /healthz`
Basic health check endpoint for Kubernetes liveness probes.

**Response:**
```
HTTP/1.1 200 OK
Content-Type: text/plain

ok
```

#### `GET /readyz`
Readiness probe endpoint for Kubernetes.

**Response:**
```
HTTP/1.1 200 OK
Content-Type: text/plain

ready
```

#### `GET /health`
Advanced health check with detailed component status.

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

{
  "status": "healthy",
  "components": {
    "database": "healthy",
    "redis": "healthy",
    "mongodb": "healthy",
    "clickhouse": "healthy"
  },
  "timestamp": "2023-01-01T00:00:00Z"
}
```

#### `GET /metrics`
Prometheus metrics endpoint.

**Response:**
```
HTTP/1.1 200 OK
Content-Type: text/plain

# HELP http_requests_total Total HTTP requests
# TYPE http_requests_total counter
http_requests_total{method="GET",endpoint="/healthz"} 42
```

### Authentication Endpoints

#### `POST /api/v1/auth/login`
User login endpoint that returns a JWT token.

**Request:**
```json
POST /api/v1/auth/login
Content-Type: application/json

{
  "username": "user@example.com",
  "password": "password123"
}
```

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

### User Management Endpoints

#### `GET /api/v1/users`
List all users (requires authentication).

**Request:**
```
GET /api/v1/users
Authorization: Bearer <token>
```

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

[
  {
    "id": "123e4567-e89b-12d3-a456-426614174000",
    "name": "John Doe",
    "email": "john@example.com",
    "created_at": "2023-01-01T00:00:00Z"
  }
]
```

#### `POST /api/v1/users`
Create a new user (requires authentication).

**Request:**
```json
POST /api/v1/users
Content-Type: application/json
Authorization: Bearer <token>

{
  "name": "Jane Doe",
  "email": "jane@example.com",
  "password": "password123"
}
```

**Response:**
```json
HTTP/1.1 201 Created
Content-Type: application/json

{
  "id": "123e4567-e89b-12d3-a456-426614174001",
  "name": "Jane Doe",
  "email": "jane@example.com",
  "created_at": "2023-01-01T00:00:00Z"
}
```

#### `GET /api/v1/users/{id}`
Get a specific user by ID (requires authentication).

**Request:**
```
GET /api/v1/users/123e4567-e89b-12d3-a456-426614174000
Authorization: Bearer <token>
```

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

{
  "id": "123e4567-e89b-12d3-a456-426614174000",
  "name": "John Doe",
  "email": "john@example.com",
  "created_at": "2023-01-01T00:00:00Z"
}
```

#### `PUT /api/v1/users/{id}`
Update a specific user by ID (requires authentication).

**Request:**
```json
PUT /api/v1/users/123e4567-e89b-12d3-a456-426614174000
Content-Type: application/json
Authorization: Bearer <token>

{
  "name": "John Smith",
  "email": "johnsmith@example.com"
}
```

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

{
  "id": "123e4567-e89b-12d3-a456-426614174000",
  "name": "John Smith",
  "email": "johnsmith@example.com",
  "created_at": "2023-01-01T00:00:00Z"
}
```

#### `DELETE /api/v1/users/{id}`
Delete a specific user by ID (requires authentication).

**Request:**
```
DELETE /api/v1/users/123e4567-e89b-12d3-a456-426614174000
Authorization: Bearer <token>
```

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

{
  "message": "User deleted successfully"
}
```

### SDK Generation Endpoints

#### `POST /sdk/generate`
Generate SDKs for various platforms.

**Request:**
```json
POST /sdk/generate
Content-Type: application/json
Authorization: Bearer <token>

{
  "type": "rest",
  "output_dir": "./sdk",
  "language": "typescript"
}
```

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

{
  "status": "success",
  "message": "REST SDK generated successfully"
}
```

#### `POST /docs/generate`
Generate API documentation.

**Request:**
```json
POST /docs/generate
Content-Type: application/json
Authorization: Bearer <token>

{
  "output_dir": "./docs"
}
```

**Response:**
```json
HTTP/1.1 200 OK
Content-Type: application/json

{
  "status": "success",
  "message": "API documentation generated successfully"
}
```

## 🔮 GraphQL API

The GraphQL API is available at `http://localhost:8080/graphql` by default.

### Schema

The GraphQL schema includes queries and mutations for user management and other core functionality.

#### Example Query
```graphql
query {
  user(id: "123e4567-e89b-12d3-a456-426614174000") {
    id
    name
    email
    createdAt
  }
}
```

#### Example Mutation
```graphql
mutation {
  createUser(input: {
    name: "Jane Doe"
    email: "jane@example.com"
    password: "password123"
  }) {
    id
    name
    email
    createdAt
  }
}
```

## 📡 gRPC API

The gRPC API is available at `http://localhost:9090` by default.

### Protocol Buffers

The service definitions are available in the `proto/` directory.

#### Example Service
```protobuf
service UserService {
  rpc GetUser(GetUserRequest) returns (GetUserResponse);
  rpc CreateUser(CreateUserRequest) returns (CreateUserResponse);
  rpc UpdateUser(UpdateUserRequest) returns (UpdateUserResponse);
  rpc DeleteUser(DeleteUserRequest) returns (DeleteUserResponse);
}
```

## 🔄 WebSocket API

Real-time communication is available through WebSocket at `ws://localhost:8080/realtime`.

### Connection
```javascript
const ws = new WebSocket('ws://localhost:8080/realtime');
ws.onopen = () => {
  console.log('Connected to WebSocket');
};
```

## 📊 Analytics API

Analytics endpoints are available for querying analytical data.

### Query Endpoint
```
POST /api/v1/analytics/query
Authorization: Bearer <token>
```

## 🔌 Plugin API

Plugin endpoints allow interaction with the WASM plugin system.

### List Plugins
```
GET /api/v1/plugins
Authorization: Bearer <token>
```

## 🛠️ Utility Endpoints

### Configuration Endpoint
```
GET /api/v1/config
Authorization: Bearer <token>
```

### Feature Flags Endpoint
```
GET /api/v1/feature-flags
Authorization: Bearer <token>
```

## 🔐 Authentication Headers

All protected endpoints require authentication using one of these headers:

### Bearer Token
```
Authorization: Bearer <jwt_token>
```

### API Key
```
X-API-Key: <api_key>
```

## 📨 Request/Response Formats

### JSON
All REST API endpoints use JSON for request and response bodies.

### Protocol Buffers
gRPC endpoints use Protocol Buffers for serialization.

### GraphQL
GraphQL endpoints use GraphQL query language.

## ⚠️ Error Responses

All APIs return standardized error responses:

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Invalid input data",
    "details": [
      {
        "field": "email",
        "message": "Invalid email format"
      }
    ]
  }
}
```

## 📈 Rate Limiting

API endpoints are rate-limited using a token bucket algorithm:

- **Limit**: 1000 requests per hour
- **Burst**: 100 requests per minute
- **Headers**: 
  - `X-RateLimit-Limit`: Request limit
  - `X-RateLimit-Remaining`: Remaining requests
  - `X-RateLimit-Reset`: Time until reset

## 📚 Next Steps

To learn more about the APIs:

1. Check the [OpenAPI specification](https://github.com/your-org/core-web/blob/main/openapi/core.yaml)
2. Review the [GraphQL schema](https://github.com/your-org/core-web/blob/main/graphql/schema.graphql)
3. Explore the [Protocol Buffers](https://github.com/your-org/core-web/blob/main/proto/core.proto)
4. Try the APIs using the [CLI Tool](CLI-Tool.md)