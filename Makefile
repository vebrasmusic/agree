BINARY := bin/agree
COVER_MIN := 90

.DEFAULT_GOAL := help

.PHONY: help build test lint cover clean

help: ## Show available targets
	@grep -E '^[a-z]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-8s %s\n", $$1, $$2}'

build: ## Build the release binary into bin/
	cargo build --release
	@mkdir -p bin && cp target/release/agree $(BINARY)

test: ## Run every test in the repo
	cargo test

lint: ## Check formatting and run clippy
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

cover: ## Run tests with coverage (including the CLI binary); fail below COVER_MIN%
	cargo llvm-cov --fail-under-lines $(COVER_MIN) --summary-only --ignore-filename-regex '(^|/)tests(\.rs|/)'

clean: ## Remove build and coverage output
	cargo clean
	rm -rf bin
