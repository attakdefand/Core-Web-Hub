#!/bin/bash

# Stop local development environment
echo "Stopping local development environment..."

# Stop docker-compose services
docker-compose -f docker/compose.dev.yml down

echo "Development environment stopped!"