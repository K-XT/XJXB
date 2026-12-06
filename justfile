set shell := ["powershell", "-NoProfile", "-Command"]

default:
	@just --list

setup:
	rustc --version
	cargo +stable --version
	python --version

check:
	cargo +stable fmt --all -- --check
	cargo +stable clippy -p sc-desktop -p workbuddy-broker --all-targets --no-deps -- -D warnings

test:
	cargo +stable test -p sc-desktop -p workbuddy-broker

test-workspace:
	cargo +stable test --workspace

verify-deps:
	python -B scripts/verify_deps.py

verify-self:
	python -B -m unittest discover -s scripts/tests -t scripts -v

verify-hygiene:
	python -B scripts/check_repo_hygiene.py

verify-all:
	python -B -m unittest discover -s scripts/tests -t scripts
	python -B scripts/verify_deps.py
	python -B scripts/check_repo_hygiene.py
	node --check apps/desktop/ui/app.js

verify-ci:
	python -B scripts/check_ci_contract.py

fmt:
	cargo +stable fmt --all

lint:
	cargo +stable clippy -p sc-desktop -p workbuddy-broker --all-targets --no-deps -- -D warnings

dev:
	$env:SC_DESKTOP_DEMO_DIR="$PWD\fixtures"; cargo +stable run -p sc-desktop --features demo-fixtures -- --demo-dir "$PWD\fixtures"

ui-dev: (dev)

build:
	cargo +stable build --release -p sc-desktop -p workbuddy-broker
