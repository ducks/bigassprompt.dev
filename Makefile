.PHONY: help setup fmt lint test build demo bootstrap-check check release-check release
CARGO := cargo
FLAGS := --workspace --locked --offline
export CARGO_TARGET_DIR := $(CURDIR)/target
BAP := $(CARGO_TARGET_DIR)/debug/bap
RELEASE := $(CARGO_TARGET_DIR)/release/bap

help:
	@echo "site-build | site-serve | site-check"
	@echo 'setup (fetch) | fmt | lint | test | build | demo | bootstrap-check'
	@echo 'check (all checks) | release-check (smoke test) | release (local archive)'
setup:
	$(CARGO) fetch --locked
fmt:
	$(CARGO) fmt --all
lint:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy $(FLAGS) --all-targets -- -D warnings
test:
	$(CARGO) test $(FLAGS)
build:
	$(CARGO) build $(FLAGS)
demo: build
	@sh scripts/demo.sh "$(BAP)"
bootstrap-check: build
	@"$(BAP)" --manifest-path examples/bootstrap/bap.toml build --check
check: lint test demo bootstrap-check
release-check:
	$(CARGO) build $(FLAGS) --release
	@"$(RELEASE)" --version
	@"$(RELEASE)" build --manifest-path examples/bootstrap/bap.toml --check
release: release-check
	@set -eu; mkdir -p dist; \
	version=$$("$(RELEASE)" --version | cut -d' ' -f2); \
	name="bap-$$version-$$(uname -s)-$$(uname -m).tar.gz"; \
	tar -czf "dist/$$name" -C target/release bap; cd dist; \
	if command -v sha256sum >/dev/null; then sha256sum "$$name" > "$$name.sha256"; \
	else shasum -a 256 "$$name" > "$$name.sha256"; fi; cat "$$name.sha256"

.PHONY: site-build site-serve site-check
site-build:
	sh site/build.sh
site-serve: site-build
	python3 -m http.server 8471 --bind 127.0.0.1 --directory target/site
site-check: site-build build
	python3 site/check.py
