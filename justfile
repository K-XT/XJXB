set shell := ["bash", "-uc"]

default:
	@just --list

setup:
	#!/usr/bin/env bash
	set -u
	missing=0
	for tool in rustc cargo just cargo-nextest cargo-deny python3; do
		if ! command -v "$tool" >/dev/null 2>&1; then
			echo "缺少工具：$tool" >&2
			case "$tool" in
				rustc|cargo) echo "  安装：rustup toolchain install 1.85.0" >&2 ;;
				just) echo "  安装：cargo install just" >&2 ;;
				cargo-nextest) echo "  安装：cargo install cargo-nextest" >&2 ;;
				cargo-deny) echo "  安装：cargo install cargo-deny" >&2 ;;
				python3) echo "  安装：https://www.python.org/downloads/" >&2 ;;
			esac
			missing=1
		fi
	done
	if [ "$missing" -eq 1 ]; then
		echo "工具链不完整，退出码 3" >&2
		exit 3
	fi
	if ! python3 -B -c 'import sys; raise SystemExit(0 if sys.version_info >= (3, 11) else 3)'; then
		echo "python3 版本低于 3.11" >&2
		exit 3
	fi
	rustc --version
	cargo --version
	python3 --version
	cargo metadata --format-version 1 >/dev/null
	python3 -B -c 'import json, subprocess; m = json.loads(subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], capture_output=True, text=True).stdout); print("members=%d" % len(m["packages"]))'

check:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo deny check

test:
	cargo nextest run --workspace

verify-deps:
	python3 -B scripts/verify_deps.py

verify-self:
	python3 -B -m unittest discover -s scripts/tests -t scripts -v

verify-placeholders:
	python3 -B scripts/check_placeholders.py

verify-hygiene:
	python3 -B scripts/check_repo_hygiene.py

verify-ci:
	python3 -B scripts/check_ci_contract.py

verify-all:
	python3 -B -m unittest discover -s scripts/tests -t scripts
	python3 -B scripts/verify_deps.py
	python3 -B scripts/check_repo_hygiene.py
	python3 -B scripts/check_placeholders.py
	python3 -B scripts/check_ci_contract.py

fmt:
	cargo fmt --all

lint:
	cargo clippy --workspace --all-targets -- -D warnings

test-regress:
	@echo "未实现：test-regress 将在 T-20 启用（依据 development.md §3 / spec §5.3.1-4）" >&2; exit 1

ui-dev:
	@echo "未实现：ui-dev 将在 T-24 启用（依据 development.md §3 / spec §5.3.1-4）" >&2; exit 1

dev:
	@echo "未实现：dev 将在 T-01 启用（依据 development.md §3 / spec §5.3.1-4）" >&2; exit 1

build:
	@echo "未实现：build 将在 T-01 启用（依据 development.md §3 / spec §5.3.1-4）" >&2; exit 1

build-mobile:
	@echo "未实现：build-mobile 将在 T-34 启用（依据 development.md §3 / spec §5.3.1-4）" >&2; exit 1