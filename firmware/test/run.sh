#!/usr/bin/env bash
# Проверяет обработчик команд прошивки компилятором MSVC.
set -euo pipefail
cd "$(dirname "$0")"
vs="$("/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -property installationPath | tr -d '\r')"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
out="$(cygpath -w "$tmp")"
printf '@call "%s\\VC\\Auxiliary\\Build\\vcvars64.bat" >nul\r\n@cl /nologo /utf-8 /std:c11 /W4 /fsanitize=address /Zi /Fe"%s\\test.exe" /Fo"%s\\test.obj" /Fd"%s\\test.pdb" test_per_key.c && "%s\\test.exe"\r\n' "$vs" "$out" "$out" "$out" "$out" > "$tmp/test.cmd"
cmd //c "$out\\test.cmd"
