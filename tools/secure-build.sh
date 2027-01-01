#!/usr/bin/env bash

set -euo pipefail

if (( $# != 2 )); then
    echo "Usage: $0 DB_KEY DB_CERT" >&2
    exit 2
fi

key=$(realpath -e -- "$1")
cert=$(realpath -e -- "$2")

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

target=x86_64-unknown-uefi

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"

case ${SIOS_FORCE_TUI:-0} in
    0)
        ui=()
        ;;

    1)
        ui=(--features force-tui)
        ;;

    *)
        echo "SIOS_FORCE_TUI must be 0 or 1" >&2
        exit 2
        ;;
esac

cargo build \
    --locked \
    --release \
    --features sign-tool \
    --bin sios-sign

signer="$CARGO_TARGET_DIR/release/sios-sign"

if ! pubkey=$("$signer" public); then
    echo "Check SIOS_KEYS or run sios-sign init once for a new installation." >&2
    exit 1
fi

if [[ ! $pubkey =~ ^[0-9a-f]{64}$ ]]; then
    echo "Invalid SIOS public key" >&2
    exit 1
fi

echo "SIOS Ed25519 public key: $pubkey"

SIOS_PUBLIC_KEY="$pubkey" cargo build \
    --locked \
    --release \
    --target "$target" \
    --bin sios-bootloader \
    "${ui[@]}"

image="$CARGO_TARGET_DIR/$target/release/sios-bootloader.efi"

out=dist/unified

mkdir -p "$out"

tmp=$(mktemp -d "$PWD/dist/.secure.XXXXXXXX")

trap 'rm -rf -- "$tmp"' EXIT

sbsign \
    --key "$key" \
    --cert "$cert" \
    --output "$tmp/BOOTX64.signed.EFI" \
    "$image"

sbverify \
    --cert "$cert" \
    "$tmp/BOOTX64.signed.EFI"

openssl x509 \
    -in "$cert" \
    -outform DER \
    -out "$tmp/sios.cer"

install -m 0755 \
    "$signer" \
    "$tmp/sios-sign"

files=(
    BOOTX64.signed.EFI
    sios.cer
    sios-sign
)

(
    cd "$tmp"

    sha256sum "${files[@]}" > SHA256SUMS
)

for file in "${files[@]}" SHA256SUMS; do
    mv -fT -- \
        "$tmp/$file" \
        "$out/$file"
done

(
    cd "$out"

    sha256sum -c SHA256SUMS
)