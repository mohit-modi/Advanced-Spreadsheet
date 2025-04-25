# Makefile for the spreadsheet project
.SILENT:
# Default target
all: spreadsheet

# Build the release version and rename it to "spreadsheet"
spreadsheet:
	cd spreadsheet_core && cargo build --release
	@if [ -f spreadsheet_core/target/release/spreadsheet_core ]; then \
		mkdir -p target/release && \
		mv spreadsheet_core/target/release/spreadsheet_core target/release/spreadsheet; \
	fi

# Build back-end
back_end:
	cd back_end && cargo build --release

# Build front-end
front_end:
	cd front_end && cargo build --release

# Clean the build artifacts
clean:
	cd spreadsheet_core && cargo clean
	cd back_end && cargo clean
	cd front_end && cargo clean
	rm -rf target/release/spreadsheet

# Run tests for all components
test:
	cd spreadsheet_core && cargo test --verbose

# Generate test coverage with tarpaulin
coverage:
	cd spreadsheet_core && cargo tarpaulin --verbose --out Html
	@echo "Coverage report generated at spreadsheet_core/tarpaulin-report.html"

# For development builds
debug:
	cd spreadsheet_core && cargo build
	cd back_end && cargo build
	cd front_end && cargo build

# Generate documentation
docs:
    # Generate rustdoc for all components
	cd spreadsheet_core && cargo doc --no-deps --document-private-items
	pdflatex -interaction=batchmode spreadsheet_documentation.tex
	@echo "spreadsheet_documentation.pdf has been created and can be found in root directory."

# Run extensions - Web Server/Client
ext1:
	@echo "Starting server and client..."
	@echo "You can access the UI at http://localhost:8080"
    # Start the back-end server
	cd front_end && trunk serve --release --port 8080
	

# Install the binary
install: spreadsheet
	@echo "Installing spreadsheet to /usr/local/bin/"
	@mkdir -p /usr/local/bin
	@cp spreadsheet_core/target/release/spreadsheet /usr/local/bin/

clean:
	rm *.aux *.log *.out *.pdf

# Help information
help:
	@echo "Spreadsheet Makefile targets:"
	@echo "  make            - Build the release version in target/release/spreadsheet"
	@echo "  make clean      - Remove all build artifacts"
	@echo "  make test       - Run all test suites"
	@echo "  make coverage   - Generate test coverage report using tarpaulin"
	@echo "  make debug      - Build debug versions"
	@echo "  make docs       - Generate Rust documentation and PDF documentation"
	@echo "  make ext1       - Run the web server and client extension"
	@echo "  make install    - Install the binary to /usr/local/bin/"
	@echo "  make help       - Show this help information"

.PHONY: all spreadsheet back_end front_end clean test coverage debug docs ext1 install help