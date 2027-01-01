#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

unset SIOS_PUBLIC_KEY SIOS_QEMU_VC

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"

target=x86_64-unknown-uefi
out=dist/release

mkdir -p "$out"

tmp=$(mktemp -d dist/.release.XXXXXXXX)

trap 'rm -rf -- "$tmp"' EXIT

cargo test --locked --workspace --all-features

build() {
    local name=$1

    shift

    cargo build \
        --locked \
        --release \
        --target "$target" \
        --bin sios-bootloader \
        "$@"

    install -m 0644 \
        "$CARGO_TARGET_DIR/$target/release/sios-bootloader.efi" \
        "$tmp/$name"
}

build BOOTX64.tui.EFI --features force-tui

build BOOTX64.EFI

if cmp -s "$tmp/BOOTX64.EFI" "$tmp/BOOTX64.tui.EFI"; then
    echo "GUI and TUI builds are identical" >&2
    exit 1
fi

install -m 0644 config.sios "$tmp/config.sios"

files=(
    BOOTX64.EFI
    BOOTX64.tui.EFI
    config.sios
)

(
    cd "$tmp"

    sha256sum "${files[@]}" > SHA256SUMS
)

for file in "${files[@]}" SHA256SUMS; do
    mv -fT "$tmp/$file" "$out/$file"
done

(
    cd "$out"

    sha256sum -c SHA256SUMS
)

echo "Release files are in $out/"