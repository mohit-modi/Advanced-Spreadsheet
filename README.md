## Project Structure

The project is divided into three main components:

- **spreadsheet_core**: Core library implementing spreadsheet functionality
- **back_end**: Terminal-based interface
- **front_end**: Web-based UI using Leptos and WebAssembly

## Prerequisites

| Software | Version | Purpose |
|----------|---------|---------|
| [Rust](https://www.rust-lang.org/) | 1.70.0+ | Core language and compiler |
| [Trunk](https://trunkrs.dev/) | 0.16.0+ | WebAssembly bundler |
| Build Essentials | - | System compiler and build tools |
| Web Browser | Chrome 80+/Firefox 75+ | For web interface |

## Installation

### Rust and Cargo

```bash
# Install Rust via rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Add WebAssembly target (required for frontend)
rustup target add wasm32-unknown-unknown

# Install optional components
rustup component add rustfmt clippy

# Debian/Ubuntu
sudo apt update
sudo apt install build-essential pkg-config libssl-dev

# Fedora/RHEL
sudo dnf install gcc make openssl-devel

cargo install trunk --version "^0.16.0"

cargo install cargo-tarpaulin

# Build everything
make

# Run the web interface (available at http://localhost)
make ext1

# Run tests
make test

# Generate code coverage report
make coverage

make docs
```
