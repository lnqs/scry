all: ci

# Check formatting without modifying files
fmt:
    cargo fmt --all -- --check

# Apply formatting
fmt-fix:
    cargo fmt --all

# Run Clippy
lint:
    cargo clippy --all-targets --all-features -- -D warnings

# Type-check
check:
    cargo check --all-targets --all-features

# Run all checks
ci: fmt lint check

# Fix formatting and then run all checks
fix:
    cargo fmt --all
    cargo clippy --all-targets --all-features --fix --allow-dirty --allow-staged
