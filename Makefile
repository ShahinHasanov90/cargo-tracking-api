.PHONY: build test run lint fmt clean

build:
	cargo build --release

test:
	cargo test -- --nocapture

run:
	cargo run

lint:
	cargo clippy -- -D warnings

fmt:
	cargo fmt

clean:
	cargo clean
