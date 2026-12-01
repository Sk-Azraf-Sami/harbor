default:
	@just --list

dev:
	pnpm --filter @harbor/desktop tauri dev

build:
	pnpm --filter @harbor/desktop tauri build

tokens:
	pnpm --filter @harbor/tokens build

fmt:
	cargo fmt --all
	pnpm -r format

lint:
	cargo clippy --workspace --all-targets -- -D warnings
	pnpm -r check

test:
	cargo test --workspace

e2e:
	cargo build -p harbor-cli
	node apps/cli/e2e/cli.mjs
	pnpm --filter @harbor/desktop e2e
