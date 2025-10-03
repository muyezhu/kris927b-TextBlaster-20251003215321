#!/bin/bash

# Test script to demonstrate configuration validation

echo "=== Testing Configuration Validation ==="
echo

echo "1. Testing valid configuration:"
echo "Running: cargo run --bin worker -- --validate-config -c config/pipeline_config.yaml"
cargo run --bin worker -- --validate-config -c config/pipeline_config.yaml
echo

echo "2. Testing invalid configuration:"
echo "Running: cargo run --bin worker -- --validate-config -c tests/config/invalid_pipeline_config.yaml"
cargo run --bin worker -- --validate-config -c tests/config/invalid_pipeline_config.yaml
echo

echo "3. Testing non-existent configuration:"
echo "Running: cargo run --bin worker -- --validate-config -c nonexistent.yaml"
cargo run --bin worker -- --validate-config -c nonexistent.yaml
echo

echo "=== Validation Test Complete ==="