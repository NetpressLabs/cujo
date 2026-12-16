.PHONY: build lint test check

build:
	cargo build

lint:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

test:
	cargo test -q --test '*'

check:
	@LOG=$$(mktemp); \
	if { cargo fmt --check && cargo clippy -q --all-targets -- -D warnings && cargo test -q --test '*'; } > "$$LOG" 2>&1; then \
		echo "PASS"; \
	else \
		cat "$$LOG"; \
		rm -f "$$LOG"; \
		exit 1; \
	fi; \
	rm -f "$$LOG"
