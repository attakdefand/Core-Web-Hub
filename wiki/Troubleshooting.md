# Troubleshooting Guide

This guide helps you identify, diagnose, and resolve common issues with the Core Web platform.

## 🚀 Startup Issues

### Application Fails to Start

**Symptoms**: Application crashes immediately or fails to bind to ports.

**Common Causes and Solutions**:

1. **Port Conflicts**
   ```bash
   # Check if port is in use
   netstat -tulpn | grep :8080
   
   # Kill process using the port
   kill -9 $(lsof -t -i:8080)
   
   # Or configure a different port
   export SERVER_PORT=8081
   ```

2. **Missing Environment Variables**
   ```bash
   # Check required environment variables
   env | grep -E "(DATABASE|REDIS|SERVER)"
   
   # Copy and modify example configuration
   cp .env.example .env
   # Edit .env with correct values
   ```

3. **Database Connection Issues**
   ```bash
   # Test database connectivity
   mysql -h localhost -P 3306 -u user -p
   
   # Check database URL format
   echo $DATABASE_URL
   # Should be: mysql://user:password@host:port/database
   ```

4. **Configuration File Errors**
   ```bash
   # Validate YAML configuration
   yamllint config/app.yaml
   
   # Check file permissions
   ls -la config/
   ```

### Docker Container Issues

**Symptoms**: Containers fail to start or exit immediately.

**Common Causes and Solutions**:

1. **Image Pull Issues**
   ```bash
   # Check Docker daemon status
   systemctl status docker
   
   # Pull image manually
   docker pull coreweb/core-web:latest
   
   # Check available images
   docker images
   ```

2. **Volume Mount Problems**
   ```bash
   # Check volume permissions
   ls -la ./logs/
   
   # Create missing directories
   mkdir -p ./logs ./config
   
   # Set correct permissions
   chown -R 1000:1000 ./logs ./config
   ```

3. **Docker Compose Issues**
   ```bash
   # Validate docker-compose file
   docker-compose config
   
   # Check service status
   docker-compose ps
   
   # View service logs
   docker-compose logs core-web
   ```

## 🌐 Network and Connectivity Issues

### API Endpoints Not Responding

**Symptoms**: HTTP requests timeout or return connection refused errors.

**Diagnosis Steps**:

1. **Check Application Health**
   ```bash
   # Local health check
   curl -v http://localhost:8080/healthz
   
   # Check if service is listening
   netstat -tulpn | grep :8080
   ```

2. **Verify Service Dependencies**
   ```bash
   # Check database connectivity
   docker-compose exec core-web nc -zv mysql 3306
   
   # Check Redis connectivity
   docker-compose exec core-web nc -zv redis 6379
   
   # Check MongoDB connectivity
   docker-compose exec core-web nc -zv mongodb 27017
   ```

3. **Review Firewall Settings**
   ```bash
   # Check local firewall
   sudo ufw status
   
   # Check Docker network
   docker network ls
   docker network inspect coreweb_default
   ```

### Slow API Responses

**Symptoms**: API calls take longer than expected to complete.

**Diagnosis Steps**:

1. **Profile Application Performance**
   ```bash
   # Enable debug logging
   export LOG_LEVEL=debug
   
   # Monitor with tracing
   export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
   ```

2. **Check Database Performance**
   ```bash
   # Monitor slow queries
   mysql -e "SHOW PROCESSLIST;"
   
   # Check database metrics
   docker-compose exec mysql mysqladmin processlist
   ```

3. **Analyze Resource Usage**
   ```bash
   # Monitor container resources
   docker stats core-web
   
   # Check system resources
   top -p $(pgrep core-web)
   ```

## 🗄️ Database Issues

### Connection Pool Exhaustion

**Symptoms**: Database errors indicating connection limits exceeded.

**Solutions**:

1. **Increase Connection Pool Size**
   ```yaml
   # config/database.yaml
   mysql:
     pool_size: 20  # Increase from default
     connection_timeout: 30
     idle_timeout: 600
   ```

2. **Optimize Query Performance**
   ```sql
   -- Add missing indexes
   CREATE INDEX idx_user_email ON users(email);
   
   -- Analyze query execution plan
   EXPLAIN SELECT * FROM users WHERE email = 'user@example.com';
   ```

3. **Monitor Connection Usage**
   ```bash
   # Check current connections
   mysql -e "SHOW STATUS LIKE 'Threads_connected';"
   
   # Monitor connection pool metrics
   curl http://localhost:8081/metrics | grep database_connections
   ```

### Data Migration Failures

**Symptoms**: Application fails to start after updates, migration errors in logs.

**Solutions**:

1. **Check Migration Status**
   ```bash
   # List applied migrations
   sqlx migrate info
   
   # Check for pending migrations
   sqlx migrate pending
   ```

2. **Rollback Failed Migrations**
   ```bash
   # Revert last migration
   sqlx migrate revert
   
   # Re-apply migrations
   sqlx migrate run
   ```

3. **Manual Migration Fixes**
   ```bash
   # Connect to database
   mysql -u user -p coreweb
   
   # Manually fix schema issues
   ALTER TABLE users ADD COLUMN created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP;
   ```

## 🔐 Authentication and Security Issues

### JWT Token Problems

**Symptoms**: Authentication failures, invalid token errors.

**Solutions**:

1. **Verify Token Configuration**
   ```bash
   # Check JWT secret
   echo $JWT_SECRET
   
   # Generate test token
   core-cli auth generate-token --user-id 1
   ```

2. **Debug Token Validation**
   ```bash
   # Decode JWT token (without verification)
   jwt decode eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...
   
   # Check token expiration
   date -d @$(jwt decode eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9... | jq -r '.exp')
   ```

### Permission Denied Errors

**Symptoms**: Access to resources denied despite authentication.

**Solutions**:

1. **Check User Roles**
   ```bash
   # List user roles
   core-cli users list-roles --user-id 1
   
   # Assign role to user
   core-cli users assign-role --user-id 1 --role admin
   ```

2. **Verify Policy Configuration**
   ```bash
   # Check Casbin policies
   core-cli auth list-policies
   
   # Add missing policy
   core-cli auth add-policy --subject user:1 --object resource:* --action read
   ```

## 📊 Monitoring and Observability Issues

### Metrics Not Available

**Symptoms**: Prometheus unable to scrape metrics, empty metrics endpoint.

**Solutions**:

1. **Check Metrics Endpoint**
   ```bash
   # Test metrics endpoint
   curl http://localhost:8081/metrics
   
   # Check metrics configuration
   echo $METRICS_ENABLED
   ```

2. **Verify Prometheus Configuration**
   ```yaml
   # prometheus.yml
   scrape_configs:
     - job_name: 'core-web'
       static_configs:
         - targets: ['core-web:8081']
   ```

3. **Debug Metrics Collection**
   ```bash
   # Enable metrics debugging
   export RUST_LOG=core_metrics=debug
   
   # Check OpenTelemetry configuration
   echo $OTEL_EXPORTER_OTLP_ENDPOINT
   ```

### Tracing Not Working

**Symptoms**: Jaeger shows no traces, missing trace context.

**Solutions**:

1. **Check Tracing Configuration**
   ```bash
   # Verify OpenTelemetry endpoint
   echo $OTEL_EXPORTER_OTLP_ENDPOINT
   
   # Check service name
   echo $OTEL_SERVICE_NAME
   ```

2. **Test Tracing Connectivity**
   ```bash
   # Test OTLP endpoint
   curl -v http://localhost:4317/v1/traces
   
   # Check Jaeger collector
   docker-compose logs otel-collector
   ```

## ⚡ Performance Issues

### High Memory Usage

**Symptoms**: Application consuming excessive memory, OOM killer activation.

**Solutions**:

1. **Monitor Memory Usage**
   ```bash
   # Check memory usage
   docker stats core-web
   
   # Profile memory allocation
   cargo flamegraph --bin core-web
   ```

2. **Optimize Memory Configuration**
   ```yaml
   # config/app.yaml
   memory:
     cache_size: 100MB  # Reduce cache size
     request_buffer: 1MB  # Limit request buffer
   ```

3. **Implement Memory Limits**
   ```yaml
   # docker-compose.yml
   services:
     core-web:
       mem_limit: 512m
       mem_reservation: 256m
   ```

### High CPU Usage

**Symptoms**: High CPU consumption, slow response times.

**Solutions**:

1. **Profile CPU Usage**
   ```bash
   # Monitor CPU usage
   top -p $(pgrep core-web)
   
   # Generate CPU profile
   cargo profdata --bin core-web
   ```

2. **Optimize Async Operations**
   ```rust
   // Use tokio::task::spawn_blocking for CPU-intensive work
   let result = tokio::task::spawn_blocking(|| {
       // CPU-intensive computation
   }).await?;
   ```

## 🐳 Docker and Container Issues

### Container Crashes

**Symptoms**: Containers exiting with error codes, restart loops.

**Solutions**:

1. **Check Container Logs**
   ```bash
   # View recent logs
   docker logs core-web --tail 100
   
   # Follow logs in real-time
   docker logs -f core-web
   
   # Check exit code
   docker inspect core-web --format='{{.State.ExitCode}}'
   ```

2. **Debug Container Environment**
   ```bash
   # Run container interactively
   docker run -it --entrypoint /bin/sh coreweb/core-web:latest
   
   # Check environment variables
   env | grep CORE
   
   # Test dependencies
   nc -zv mysql 3306
   ```

### Volume Permission Issues

**Symptoms**: Permission denied errors when accessing mounted volumes.

**Solutions**:

1. **Fix Volume Permissions**
   ```bash
   # Set correct ownership
   sudo chown -R 1000:1000 ./logs ./config
   
   # Set correct permissions
   sudo chmod -R 755 ./logs ./config
   
   # Use Docker user mapping
   docker run --user 1000:1000 coreweb/core-web:latest
   ```

2. **Use Named Volumes**
   ```yaml
   # docker-compose.yml
   services:
     core-web:
       volumes:
         - logs:/app/logs
         - config:/app/config
   
   volumes:
     logs:
     config:
   ```

## ☸️ Kubernetes Issues

### Pod Stuck in Pending State

**Symptoms**: Pods not starting, stuck in Pending or ContainerCreating state.

**Solutions**:

1. **Check Resource Constraints**
   ```bash
   # Check pod status
   kubectl describe pod core-web-xyz
   
   # Check resource quotas
   kubectl describe quota
   
   # Check node resources
   kubectl describe nodes
   ```

2. **Verify Persistent Volumes**
   ```bash
   # Check PV claims
   kubectl get pvc
   
   # Check PV status
   kubectl get pv
   
   # Describe PV claim
   kubectl describe pvc coreweb-data
   ```

### Service Connectivity Issues

**Symptoms**: Services unable to communicate, connection timeouts.

**Solutions**:

1. **Check Network Policies**
   ```bash
   # List network policies
   kubectl get networkpolicies
   
   # Describe policy
   kubectl describe networkpolicy core-web
   ```

2. **Test Service Connectivity**
   ```bash
   # Test DNS resolution
   kubectl exec -it core-web-xyz -- nslookup mysql
   
   # Test port connectivity
   kubectl exec -it core-web-xyz -- nc -zv mysql 3306
   
   # Check service endpoints
   kubectl get endpoints core-web
   ```

## 🛠️ Development Environment Issues

### Build Failures

**Symptoms**: Compilation errors, missing dependencies.

**Solutions**:

1. **Update Dependencies**
   ```bash
   # Update Cargo.lock
   cargo update
   
   # Check for outdated dependencies
   cargo outdated
   
   # Clean and rebuild
   cargo clean && cargo build
   ```

2. **Verify Rust Toolchain**
   ```bash
   # Check Rust version
   rustc --version
   
   # Update toolchain
   rustup update
   
   # Check components
   rustup component list --installed
   ```

### Test Failures

**Symptoms**: Tests failing, inconsistent test results.

**Solutions**:

1. **Run Tests with Logging**
   ```bash
   # Enable test logging
   RUST_LOG=debug cargo test
   
   # Run specific test
   cargo test test_user_authentication
   
   # Run tests in sequence
   cargo test -- --test-threads=1
   ```

2. **Check Test Environment**
   ```bash
   # Verify test database
   echo $TEST_DATABASE_URL
   
   # Check test configuration
   cat config/test.yaml
   
   # Run integration tests
   cargo test --features integration
   ```

## 📚 Related Documentation

- [Development Setup](Development-Setup.md) - Setting up the development environment
- [Configuration Guide](Configuration.md) - Configuration options and management
- [Monitoring Guide](Monitoring.md) - Observability and monitoring setup
- [Security Guide](Security.md) - Security considerations and best practices

## 🆘 Getting Additional Help

If you're unable to resolve an issue with the information in this guide:

1. **Check GitHub Issues**: Search [existing issues](https://github.com/your-org/core-web/issues)
2. **Open a New Issue**: Provide detailed information about your problem
3. **Join Community Chat**: Get real-time help from other users
4. **Contact Support**: For enterprise support options

When reporting issues, include:
- Core Web version
- Operating system and version
- Error messages and logs
- Steps to reproduce
- Configuration details (without sensitive information)