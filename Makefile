.PHONY: build test lint run-index clean

build:
	cargo build --release

test:
	cargo test --workspace

lint:
	cargo fmt --all -- --check
	cargo clippy --workspace -- -D warnings

run-index:
	cargo run --bin vrs-index -- --once

clean:
	cargo clean
	rm -f *.db *.db-shm *.db-wal
