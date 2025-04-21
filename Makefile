# Makefile for the spreadsheet project

# Default target
all: spreadsheet

# Build the release version and rename it to "spreadsheet"
spreadsheet:
	cargo build --release
	@if [ -f target/release/spreadsheet_backend ]; then \
		cp target/release/spreadsheet_backend target/release/spreadsheet; \
	fi

# Clean the build artifacts
clean:
	cargo clean

# Run tests
test:
	cargo test

# For development builds
debug:
	cargo build

# Install the binary
install: spreadsheet
	@echo "Installing spreadsheet to /usr/local/bin/"
	@cp target/release/spreadsheet /usr/local/bin/

# Help information
help:
	@echo "Spreadsheet Makefile targets:"
	@echo "  make            - Build the release version in target/release/spreadsheet"
	@echo "  make clean      - Remove all build artifacts"
	@echo "  make test       - Run the test suite"
	@echo "  make debug      - Build a debug version"
	@echo "  make install    - Install the binary to /usr/local/bin/"
	@echo "  make help       - Show this help information"

.PHONY: all spreadsheet clean test debug install help