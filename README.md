## Project Structure

The project is divided into three main components:

- **spreadsheet_core**: Basic functionality required by autograder and includes unit tests and also have continuous integration (which can be seen in github actions)
- **back_end**: back_end source code for web-based UI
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

# Install Trunk for WebAssembly bundling
cargo install trunk --version "^0.16.0"

# Install Cargo-Tarpaulin for code coverage
cargo install cargo-tarpaulin

# Build spreadsheet binary in target/release 
make

# Run the web interface (available at http://localhost:8080)
make ext1

# Run tests
make test

# Generate code coverage report
make coverage

# Generate documentation
make docs
```

#### Note: We are using port 8080 and the extension can be accessible at http://localhost:8080

To manually check for code style and potential issues in each component:

``` bash
# Check formatting
cd spreadsheet_core && cargo fmt -- --check
cd back_end && cargo fmt -- --check
cd front_end && cargo fmt -- --check

# Run linter
cd spreadsheet_core && cargo clippy -- -D warnings
cd back_end && cargo clippy -- -D warnings
cd front_end && cargo clippy -- -D warnings
```

We have also integrated continuous integration in our github which can be seen on our github actions and ci.yml file in .github/workflows/ci.yml