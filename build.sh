#!/usr/bin/env bash
set -euo pipefail

APP_NAME="shadesync"
BIN_NAME="${APP_NAME}-linux-x86_64"

optimize_binary() {
    local bin_path="$1"
    strip --strip-all \
        --remove-section=.comment \
        --remove-section=.note \
        --remove-section=.note.gnu.build-id \
        "${bin_path}" 2>/dev/null || true

    if command -v upx >/dev/null 2>&1; then
        echo "==> Compressing binary with UPX..."
        upx --best --lzma "${bin_path}" >/dev/null
    fi
}

case "${1:-}" in
    --clean)
        echo "==> Cleaning target/ and dist/..."
        cargo clean
        rm -rf dist
        ;;
    --fast)
        echo "==> Building fast-release binary (skips full LTO & UPX)..."
        cargo build --profile fast-release
        mkdir -p dist
        cp "target/fast-release/${APP_NAME}" "dist/${BIN_NAME}"
        chmod +x "dist/${BIN_NAME}"
        echo "==> Done: dist/${BIN_NAME} ($(du -h "dist/${BIN_NAME}" | cut -f1))"
        ;;
    --install)
        echo "==> Building release binary..."
        cargo build --release
        optimize_binary "target/release/${APP_NAME}"
        echo "==> Installing to ~/.local/bin and Application Menu..."
        ./target/release/${APP_NAME} --install
        ;;
    --release|"")
        echo "==> Building release binary..."
        cargo build --release
        mkdir -p dist
        cp "target/release/${APP_NAME}" "dist/${BIN_NAME}"
        optimize_binary "dist/${BIN_NAME}"
        chmod +x "dist/${BIN_NAME}"
        (cd dist && sha256sum "${BIN_NAME}" > "${BIN_NAME}.sha256")
        echo "==> Done: dist/${BIN_NAME} ($(du -h "dist/${BIN_NAME}" | cut -f1))"
        ;;
    --help|-h)
        echo "Usage: ./build.sh [--release | --fast | --install | --clean]"
        ;;
    *)
        echo "[ERROR] Unknown option: $1"
        exit 1
        ;;
esac
