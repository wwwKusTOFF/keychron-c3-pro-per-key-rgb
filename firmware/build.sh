#!/usr/bin/env bash
# Собирает прошивку. В клавиатуру ничего не пишет.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
tools="$(cd "${KEYCHORN_TOOLS:-$root/../keychorn-tools}" && pwd)"
export PATH="$tools/uv/qmk/Scripts:$tools/gcc/qmk_toolchains_windowsX64/bin:$tools/msysmake/usr/bin:$tools/flash:$PATH"
map="$tools/qmk/keyboards/keychron/c3_pro/ansi/rgb/keymaps/keychorn"
mkdir -p "$map"
cp "$root"/firmware/keychorn/* "$map/"
cd "$tools/qmk"
export QMK_HOME="$tools/qmk" SKIP_GIT=yes
qmk compile -j "${JOBS:-6}" -kb keychron/c3_pro/ansi/rgb -km keychorn -e COLOR=false
# С 0x20000 начинается сектор своей анимации, прошивка не должна до него доставать.
size=$(stat -c %s keychron_c3_pro_ansi_rgb_keychorn.bin)
if [ "$size" -gt 131072 ]; then
    echo "Прошивка слишком большая: $size байт" >&2
    exit 1
fi
mkdir -p "$root/firmware/out"
cp keychron_c3_pro_ansi_rgb_keychorn.bin "$root/firmware/out/"
sha256sum "$root/firmware/out/keychron_c3_pro_ansi_rgb_keychorn.bin"
