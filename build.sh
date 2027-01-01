#!/usr/bin/env bash
set -euo pipefail

APP_NAME="shadesync"
BIN_NAME="${APP_NAME}-linux-x86_64"

case "${1:-}" in
    --clean)
        echo "==> Cleaning target/ and dist/..."
        cargo clean
        rm -rf dist
        ;;
    --install)
        echo "==> Building release binary..."
        cargo build --release
        echo "==> Installing to ~/.local/bin and Application Menu..."
        ./target/release/${APP_NAME} --install
        ;;
    --release|"")
        echo "==> Building release binary..."
        cargo build --release
        mkdir -p dist
        cp "target/release/${APP_NAME}" "dist/${BIN_NAME}"
        chmod +x "dist/${BIN_NAME}"
        (cd dist && sha256sum "${BIN_NAME}" > "${BIN_NAME}.sha256")
        echo "==> Done: dist/${BIN_NAME} ($(du -h "dist/${BIN_NAME}" | cut -f1))"
        ;;
    --help|-h)
        echo "Usage: ./build.sh [--release | --install | --clean]"
        ;;
    *)
        echo "[ERROR] Unknown option: $1"
        exit 1
        ;;
esac

