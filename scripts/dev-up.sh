#!/bin/bash

# Start local development environment with all services
echo "Starting local development environment..."

# Create necessary directories
mkdir -p ./data/mysql ./data/redis ./data/mongo ./data/clickhouse

# Start docker-compose with all services
docker-compose -f docker/compose.dev.yml up -d

echo "Development environment started!"
echo "Services:"
echo "  - MySQL: localhost:3306"
echo "  - Redis: localhost:6379"
echo "  - MongoDB: localhost:27017"
echo "  - ClickHouse: localhost:8123 (HTTP), localhost:9000 (TCP)"
echo "  - OpenTelemetry Collector: localhost:4317 (gRPC), localhost:4318 (HTTP)"