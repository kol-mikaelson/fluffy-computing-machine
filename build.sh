#!/bin/bash

# Build script for Class Attendance Agent
set -e

echo "🔨 Building Class Attendance Agent..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed. Please install Rust first."
    echo "Visit: https://rustup.rs/"
    exit 1
fi

# Check if Chrome is installed
if ! command -v google-chrome &> /dev/null && ! command -v chromium-browser &> /dev/null && ! command -v chromium &> /dev/null; then
    echo "⚠️  Warning: Chrome/Chromium not found. Please install Chrome or Chromium."
fi

# Create logs directory
mkdir -p logs

# Build in release mode
echo "📦 Building release binary..."
cargo build --release

# Check if build was successful
if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo "📁 Binary location: target/release/attendance-agent"
    
    # Show binary info
    echo ""
    echo "📊 Binary information:"
    ls -lh target/release/attendance-agent
    
    # Test if binary runs
    echo ""
    echo "🧪 Testing binary..."
    ./target/release/attendance-agent --version
    
    echo ""
    echo "🚀 Ready to run! Use:"
    echo "  ./target/release/attendance-agent start"
    echo "  ./target/release/attendance-agent status"
    echo ""
    echo "📖 See README.md for detailed usage instructions."
else
    echo "❌ Build failed!"
    exit 1
fi
