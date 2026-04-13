#!/bin/bash

# Zuoyou Manager - Quick Start Script

echo "====================================="
echo "  Zuoyou Manager - Getting Started"
echo "====================================="
echo ""

# Check if pnpm is installed
if ! command -v pnpm &> /dev/null; then
    echo "Installing pnpm..."
    npm install -g pnpm
fi

# Build frontend
echo ""
echo "Step 1: Building frontend..."
cd web
pnpm install
pnpm build
cd ..

# Run backend
echo ""
echo "Step 2: Starting backend server..."
echo "The server will be available at http://localhost:3000"
echo "Press Ctrl+C to stop the server"
echo ""

cargo run
