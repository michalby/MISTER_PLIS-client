#!/usr/bin/env bash
# Put Python into the app before building it: python-build-standalone (relocatable), checked against its SHA-256,
# unpacked into src-tauri/resources/python/<arch>/python/. The app copies it to the computer on first start.
#   ./scripts/fetch-python.sh mac       both Mac kinds (Apple Silicon and Intel: one universal app)
#   ./scripts/fetch-python.sh windows   Windows x64 (or run scripts/fetch-python.ps1 on Windows)
#   ./scripts/fetch-python.sh linux     for trying the app on Linux while developing
# To update Python: pick a release at https://github.com/astral-sh/python-build-standalone/releases, take the three
# lines from its SHA256SUMS, and change PY_VERSION, PY_RELEASE and the checksums below (and in fetch-python.ps1).
set -euo pipefail
cd "$(dirname "$0")/.."

PY_VERSION=3.12.13
PY_RELEASE=20260623
# a function, not an associative array: macOS's own bash is 3.2, which has none
expected_sha() {
  case "$1" in
    aarch64-apple-darwin) echo 41df7d3ae4757e84b97874f76d634268456aaa271740d33f968d826374998fb7 ;;
    x86_64-apple-darwin) echo a6bbea996c5f14eb55ab275889d2df45408deec504b4a7219d7b59c045b2555e ;;
    x86_64-pc-windows-msvc) echo de3e362376859b060fa8b856c434efa81fcf6d4ede3d6e177c7e2169670cac50 ;;
    x86_64-unknown-linux-gnu) echo 10a452caac7041357805f0c19a60576df53f1ab06d1abfc9200f1f0157cb3bd1 ;;
  esac
}

case "${1:-}" in
  mac) TARGETS=(aarch64-apple-darwin x86_64-apple-darwin) ;;
  windows) TARGETS=(x86_64-pc-windows-msvc) ;;
  linux) TARGETS=(x86_64-unknown-linux-gnu) ;;
  *) echo "Usage: $0 mac|windows|linux"; exit 1 ;;
esac

sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }

CACHE=build/python
mkdir -p "$CACHE"
rm -rf src-tauri/resources/python/aarch64 src-tauri/resources/python/x86_64
for t in "${TARGETS[@]}"; do
  file="cpython-${PY_VERSION}+${PY_RELEASE}-${t}-install_only_stripped.tar.gz"
  url="https://github.com/astral-sh/python-build-standalone/releases/download/${PY_RELEASE}/${file/+/%2B}"
  if [ ! -f "$CACHE/$file" ]; then
    echo "Downloading Python ${PY_VERSION} for ${t}…"
    curl -fL --progress-bar -o "$CACHE/$file.part" "$url"
    mv "$CACHE/$file.part" "$CACHE/$file"
  fi
  if [ "$(sha256 "$CACHE/$file")" != "$(expected_sha "$t")" ]; then
    rm -f "$CACHE/$file"
    echo "The download for ${t} doesn't match its checksum — deleted it; run this again."; exit 1
  fi
  arch="${t%%-*}"
  mkdir -p "src-tauri/resources/python/$arch"
  tar -xzf "$CACHE/$file" -C "src-tauri/resources/python/$arch"
  echo "Python for ${t} → src-tauri/resources/python/$arch/python"
done
