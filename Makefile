APP_NAME := Rookery.app
BUNDLE_APP := target/release/bundle/macos/$(APP_NAME)
INSTALL_PATH := /Applications/$(APP_NAME)
LSREGISTER := /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister

.PHONY: dev build build-app install open test check clean

dev:
	npm run dev

build: build-app

build-app:
	npm run build:app

install: build-app
	@if pgrep -x "rookery-host" >/dev/null 2>&1 || pgrep -x "Rookery" >/dev/null 2>&1; then \
		echo "Stopping running Rookery instance..."; \
		pkill -x "rookery-host" 2>/dev/null || true; \
		pkill -x "Rookery" 2>/dev/null || true; \
		sleep 0.5; \
	fi
	rm -rf "$(INSTALL_PATH)"
	cp -R "$(BUNDLE_APP)" "$(INSTALL_PATH)"
	touch "$(INSTALL_PATH)"
	$(LSREGISTER) -f "$(INSTALL_PATH)" >/dev/null 2>&1 || true
	@echo "Installed $(INSTALL_PATH)"

open:
	open -a "$(INSTALL_PATH)"

test:
	cargo test --workspace

check:
	cargo fmt --all && npm run check:ci

clean:
	rm -rf target/release/bundle ui/popover/dist
