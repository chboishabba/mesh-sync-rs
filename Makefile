.PHONY: build check run install clean dev

build:
	nix build .#mesh-sync

check:
	nix develop -c cargo check

run:
	nix develop -c cargo run

install: build
	@BIN=$$(readlink -f result/bin/mesh-sync); \
	sed "s|ExecStart=.*|ExecStart=$$BIN|" \
		< systemd/mesh-sync.service.in \
		> ~/.config/systemd/user/solfunmeme-mesh-sync.service; \
	systemctl --user daemon-reload; \
	echo "installed: $$BIN"

enable: install
	systemctl --user unmask solfunmeme-mesh-sync.service solfunmeme-mesh-sync.timer 2>/dev/null || true
	systemctl --user enable --now solfunmeme-mesh-sync.timer
	@echo "enabled"

clean:
	rm -rf result target

dev:
	nix develop

static:
	nix build .#static
	@echo "static binary: $$(file result/bin/mesh-sync)"

bundle: static
	mkdir -p dist
	cp result/bin/mesh-sync dist/mesh-sync-x86_64-linux-static
	@echo "dist/mesh-sync-x86_64-linux-static ready for Colab/Kaggle"
