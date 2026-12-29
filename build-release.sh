#!/usr/bin/env bash
# Собирает exe для раздачи: без путей и имени пользователя сборщика внутри.
set -euo pipefail
cd "$(dirname "$0")"
cargo_home="$(cygpath -w "${CARGO_HOME:-$HOME/.cargo}")"
sep=$'\x1f' # путь может содержать пробел, поэтому не RUSTFLAGS
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$cargo_home=cargo${sep}--remap-path-prefix=$(cygpath -w "$PWD")=keychorn${sep}-Ctarget-feature=+crt-static"
build="${CARGO_TARGET_DIR:-../keychorn-build}/dist"
cargo build --release --locked --target-dir "$build"
exe="$build/release/keychorn.exe"
# grep: 0 — нашёл, 1 — не нашёл, остальное — сбой самой проверки. Подходит только 1.
code=0
LC_ALL=C grep -aqF "$(basename "$HOME")" "$exe" || code=$?
if [ "$code" -ne 1 ]; then
    echo "В exe остался путь пользователя или проверка не сработала (код $code)" >&2
    exit 1
fi
code=0
LC_ALL=C grep -aqi 'vcruntime140' "$exe" || code=$?
if [ "$code" -ne 1 ]; then
    echo "exe требует vcruntime140.dll, её нет на чистой Windows (код $code)" >&2
    exit 1
fi
mkdir -p dist
cp "$exe" dist/
sha256sum dist/keychorn.exe
