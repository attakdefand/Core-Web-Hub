# WebSocket Gateway

The WebSocket Gateway provides real-time, bidirectional communication capabilities for the Core Web platform, enabling features like live notifications, chat, collaborative editing, and real-time data updates.

## 🏗️ Architecture

The WebSocket Gateway is built on top of the Tokio and Axum frameworks and provides:

- **Real-time Communication**: Bidirectional WebSocket connections
- **Message Broadcasting**: Efficient message distribution to multiple clients
- **Authentication & Authorization**: JWT-based authentication for WebSocket connections
- **Room/Channel System**: Logical grouping of connections
- **Message Persistence**: Optional message storage for offline delivery
- **Rate Limiting**: Connection and message rate limiting
- **Observability**: OpenTelemetry tracing and metrics

## 🔧 Configuration

The WebSocket Gateway can be configured through:

1. **Environment Variables**: Defined in `.env` file
2. **Configuration Files**: YAML/JSON files in the `configs/` directory
3. **Command Line Arguments**: Passed to the binary at startup

### Key Configuration Options

| Option | Environment Variable | Default | Description |
|--------|---------------------|---------|-------------|
| Port | `WS_PORT` | 8082 | WebSocket port |
| Host | `WS_HOST` | 0.0.0.0 | Host binding address |
| TLS | `WS_TLS_ENABLED` | false | Enable secure WebSocket (WSS) |
| Max Connections | `WS_MAX_CONNECTIONS` | 10000 | Maximum concurrent connections |
| Message Buffer | `WS_MESSAGE_BUFFER` | 100 | Per-connection message buffer size |

## 🌐 Connection Lifecycle

### 1. Connection Establishment
```javascript
// Client-side connection
const ws = new WebSocket('ws://localhost:8082/ws');
ws.onopen = () => {
  // Authentication
  ws.send(JSON.stringify({
    type: 'auth',
    token: 'jwt-token'
  }));
};
```

### 2. Authentication
- JWT token validation
- User session creation
- Permission verification
- Connection metadata association

### 3. Message Exchange
- JSON message format
- Message type routing
- Broadcast to rooms/channels
- Private messaging

### 4. Disconnection
- Graceful cleanup
- Session termination
- Resource release
- Offline message queuing (if enabled)

## 📦 Features

### Rooms & Channels
Logical grouping of WebSocket connections for targeted message delivery:

```javascript
// Join a room
ws.send(JSON.stringify({
  type: 'join_room',
  room: 'project-123'
}));

// Send message to room
ws.send(JSON.stringify({
  type: 'room_message',
  room: 'project-123',
  content: 'Hello everyone!'
}));
```

### Presence System
Real-time user presence information:

- Online/offline status
- User activity tracking
- Typing indicators
- Custom presence states

### Message History
Optional message persistence and retrieval:

- Configurable retention periods
- Message pagination
- Search capabilities
- Export functionality

## 🔒 Security Features

### Authentication
- JWT token validation for connection establishment
- Session-based authentication
- Token refresh mechanisms
- Revocation support

### Authorization
- Room/channel access control
- Message type permissions
- Rate limiting per user
- Connection quotas

### Data Protection
- Message encryption (optional)
- Secure WebSocket (WSS) support
- CORS configuration
- Input validation and sanitization

## ⚡ Performance Optimization

### Connection Management
- Efficient connection pooling
- Memory-optimized data structures
- Connection lifecycle management
- Graceful degradation under load

### Message Processing
- Async message handling
- Batch processing capabilities
- Message compression
- Efficient serialization

### Scalability
- Horizontal scaling support
- Redis-backed session storage
- Load balancing compatibility
- Sticky session requirements

## 📊 Monitoring & Observability

The WebSocket Gateway integrates with OpenTelemetry for comprehensive observability:

### Metrics
- Active connection counts
- Message throughput rates
- Latency histograms
- Error rates and types

### Tracing
- Connection establishment traces
- Message flow tracing
- Error tracing with context
- Performance bottleneck identification

### Logging
- Structured connection logs
- Message audit trails
- Error and warning logs
- Debug-level diagnostic information

## 🛠️ Client Integration

### JavaScript/TypeScript
```javascript
class WebSocketClient {
  constructor(url) {
    this.ws = new WebSocket(url);
    this.setupEventHandlers();
  }
  
  setupEventHandlers() {
    this.ws.onopen = () => this.onOpen();
    this.ws.onmessage = (event) => this.onMessage(event);
    this.ws.onclose = () => this.onClose();
    this.ws.onerror = (error) => this.onError(error);
  }
  
  sendMessage(type, payload) {
    this.ws.send(JSON.stringify({ type, payload }));
  }
}
```

### Mobile SDKs
- iOS WebSocket client
- Android WebSocket client
- React Native integration
- Flutter support

## 📚 Related Documentation

- [API Reference](API-Reference.md) - WebSocket API endpoints
- [Authentication Guide](Authentication.md) - Authentication implementation
- [Deployment Guide](Deployment.md) - Deployment strategies
- [Monitoring Guide](Monitoring.md) - Observability setup

## 🆘 Troubleshooting

Common issues and solutions:

1. **Connection failures**
   - Check port and host configuration
   - Verify TLS certificate settings
   - Review firewall rules

2. **Authentication errors**
   - Validate JWT token format
   - Check token expiration
   - Verify user permissions

3. **Message delivery issues**
   - Review room/channel membership
   - Check message format
   - Monitor rate limiting

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).