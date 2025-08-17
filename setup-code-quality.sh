#!/bin/bash

# Setup script for code quality tools
# This script installs and configures all necessary tools for development

set -e

echo "🔧 Setting up code quality tools for pca9546a-rs..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Install Rust components
print_status "Installing Rust components..."
rustup component add rustfmt clippy

# Check for Node.js/npm/bun
if command_exists bun; then
    print_success "Bun is already installed"
    PACKAGE_MANAGER="bun"
elif command_exists npm; then
    print_success "npm is available"
    PACKAGE_MANAGER="npm"
else
    print_error "Neither bun nor npm is available. Please install Node.js or Bun."
    exit 1
fi

# Install commitlint and markdownlint
print_status "Installing commitlint and markdownlint..."
if [ "$PACKAGE_MANAGER" = "bun" ]; then
    bun add -g @commitlint/cli @commitlint/config-conventional markdownlint-cli2
else
    npm install -g @commitlint/cli @commitlint/config-conventional markdownlint-cli2
fi

# Install lefthook
print_status "Installing lefthook..."
if command_exists lefthook; then
    print_success "lefthook is already installed"
else
    if command_exists go; then
        go install github.com/evilmartians/lefthook@latest
    elif command_exists brew; then
        brew install lefthook
    elif command_exists curl; then
        curl -1sLf 'https://dl.cloudsmith.io/public/evilmartians/lefthook/setup.deb.sh' | sudo -E bash
        sudo apt install lefthook
    else
        print_error "Could not install lefthook. Please install it manually."
        print_status "Visit: https://github.com/evilmartians/lefthook#installation"
        exit 1
    fi
fi

# Install lefthook hooks
print_status "Installing git hooks..."
lefthook install

# Install additional Rust tools
print_status "Installing additional Rust tools..."

# cargo-edit for version management
if ! command_exists cargo-set-version; then
    cargo install cargo-edit
fi

# cargo-tarpaulin for code coverage (optional)
if ! command_exists cargo-tarpaulin; then
    print_status "Installing cargo-tarpaulin for code coverage..."
    cargo install cargo-tarpaulin
fi

# Verify installation
print_status "Verifying installation..."

# Test Rust tools
cargo fmt --version >/dev/null && print_success "rustfmt is working"
cargo clippy --version >/dev/null && print_success "clippy is working"

# Test Node.js tools
if command_exists commitlint; then
    print_success "commitlint is working"
else
    print_warning "commitlint may not be in PATH"
fi

if command_exists markdownlint-cli2; then
    print_success "markdownlint-cli2 is working"
else
    print_warning "markdownlint-cli2 may not be in PATH"
fi

# Test lefthook
lefthook version >/dev/null && print_success "lefthook is working"

print_success "Code quality tools setup complete!"
print_status "You can now use the following commands:"
echo "  - cargo fmt                    # Format code"
echo "  - cargo clippy                 # Lint code"
echo "  - cargo test                   # Run tests"
echo "  - lefthook run pre-commit      # Run pre-commit hooks manually"
echo "  - markdownlint-cli2 '**/*.md'  # Lint markdown files"

print_status "Git hooks are now active. They will run automatically on commit and push."
