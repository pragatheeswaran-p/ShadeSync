#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIST_DIR="$ROOT_DIR/dist"
BIN_NAME="shadesync"
OUT_NAME="shadesync-linux-x86_64"

mkdir -p "$DIST_DIR"

if [[ "${1:-}" == "--fast" ]]; then
    echo "==> Building fast-release binary (skips full LTO & UPX)..."
    cargo build --profile fast-release --manifest-path "$ROOT_DIR/Cargo.toml"
    SRC_BIN="$ROOT_DIR/target/fast-release/$BIN_NAME"
else
    echo "==> Building full release binary..."
    cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml"
    SRC_BIN="$ROOT_DIR/target/release/$BIN_NAME"
    strip --strip-all "$SRC_BIN" 2>/dev/null || true
    if command -v upx >/dev/null 2>&1; then
        echo "==> Compressing binary with UPX..."
        upx --best --lzma "$SRC_BIN" >/dev/null 2>&1 || true
    fi
fi

cp -f "$SRC_BIN" "$DIST_DIR/$OUT_NAME"
chmod +x "$DIST_DIR/$OUT_NAME"

(
    cd "$DIST_DIR"
    sha256sum "$OUT_NAME" > "$OUT_NAME.sha256"
    sha256sum -c "$OUT_NAME.sha256"
)

echo "==> Build ready: $DIST_DIR/$OUT_NAME ($(du -h "$DIST_DIR/$OUT_NAME" | cut -f1))"
