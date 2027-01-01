# Installation

## Requirements

SIOS Bootloader requires an x86_64 processor, 64-bit UEFI
firmware and a firmware-accessible EFI System Partition.

Before installation, identify the EFI System Partition and
the root filesystem.

```bash
lsblk -o NAME,FSTYPE,MOUNTPOINTS,UUID,PARTUUID
```

```bash
findmnt -no UUID /
```

```bash
findmnt --mountpoint /boot
```

The following examples assume that the EFI System Partition
is mounted at `/boot`.

Adjust all paths if your ESP is mounted elsewhere.

Keep an alternative working boot entry available until
SIOS has successfully booted your operating system.

## Download

Download the latest stable release from
[GitHub Releases](https://github.com/sios-corporation/sios-bootloader/releases/latest).

| File | Description |
|---|---|
| `BOOTX64.EFI` | Graphical bootloader with automatic text fallback |
| `BOOTX64.tui.EFI` | Text-only bootloader |
| `config.sios` | Example configuration |
| `SHA256SUMS` | SHA-256 integrity checksums |

Download all four files into the same directory.

Verify the files before modifying the configuration.

```bash
sha256sum -c SHA256SUMS
```

Both official EFI executables are unsigned and intended
for systems with Secure Boot disabled.

## Upgrade

Back up the existing installation before replacing any files.

For an existing installation mounted at `/boot`, run

```bash
mkdir -p "$HOME/sios-backups"

sudo cp -a /boot/EFI/SIOS \
    "$HOME/sios-backups/SIOS-$(date +%Y%m%d-%H%M%S)"
```

Replace the installed executable with the selected build.

```bash
sudo install -m 0644 BOOTX64.EFI \
    /boot/EFI/SIOS/BOOTX64.EFI

sync
```

Preserve your existing configuration.

For the text-only build, use `BOOTX64.tui.EFI` as the
source executable.

Existing Secure Boot installations should follow the
custom signing procedure before replacing the executable.

## Build

### Requirements

- Current stable Rust toolchain.
- Cargo.
- Rustup.
- Git.
- Linux for the release and signing scripts.

### Clone the repository

```bash
git clone https://github.com/sios-corporation/sios-bootloader.git

cd sios-bootloader
```

### Install the compilation target

```bash
rustup target add x86_64-unknown-uefi
```

### Run tests

```bash
cargo test --locked --workspace --all-features
```

### Graphical build

```bash
cargo build --locked --release \
    --target x86_64-unknown-uefi \
    --bin sios-bootloader
```

### Text-only build

```bash
cargo build --locked --release \
    --target x86_64-unknown-uefi \
    --bin sios-bootloader \
    --features force-tui
```

### Build output

```text
target/x86_64-unknown-uefi/release/sios-bootloader.efi
```

Both variants share this output path. Preserve the first
executable before building another variant.

### Release builds

```bash
bash tools/release.sh
```

### Custom Secure Boot builds

SIOS supports custom Secure Boot installations using an
EFI signing certificate and a separate Ed25519 key pair
for native Linux boot verification.

This procedure assumes that your firmware already trusts
your EFI signing certificate.

Install the signing dependencies.

On Arch Linux:

```bash
sudo pacman -S --needed openssl sbsigntools
```

Build the signing utility.

```bash
cargo build --locked --release \
    --features sign-tool \
    --bin sios-sign
```

Initialize the SIOS signing key pair once for a new installation.

```bash
sudo ./target/release/sios-sign init
```

The default key directory is `/etc/sios/keys`.

| File | Purpose |
|---|---|
| `private.key` | Private Ed25519 signing key |
| `public.key` | Public verification key |

Keep private keys outside the EFI System Partition.

Build the signed executable using your own EFI signing
key and certificate.

```bash
bash tools/secure-build.sh \
    ~/sios-db/db.key \
    ~/sios-db/db.crt
```

The signed executable is generated at

```text
dist/unified/BOOTX64.signed.EFI
```

Install the signed executable under the standard
`BOOTX64.EFI` filename.

After reviewing your configuration, kernel and initrd files,
generate the boot manifest.

```bash
sudo ./dist/unified/sios-sign sign /boot
```

Verify the generated manifest.

```bash
sudo ./dist/unified/sios-sign verify /boot
```

The manifest is stored at

```text
/boot/EFI/SIOS/cfg/boot.sig
```

Repeat signing and verification after changing the configuration,
kernel, initrd images or kernel command line.

Use `volume: "self"` for signed native Linux entries.

The signing utility does not enroll certificates into firmware
or modify firmware Secure Boot keys.

## Install

The expected installation layout is

```text
EFI/
└── SIOS/
    ├── BOOTX64.EFI
    └── cfg/
        └── config.sios
```

Custom Secure Boot installations additionally require
the generated `boot.sig` manifest.

Edit the example configuration before installation.

Replace the example root filesystem UUID and verify the
kernel and initrd paths.

For a fresh graphical installation, run

```bash
sudo mkdir -p /boot/EFI/SIOS/cfg

sudo cp -n BOOTX64.EFI \
    /boot/EFI/SIOS/BOOTX64.EFI

sudo cp -n config.sios \
    /boot/EFI/SIOS/cfg/config.sios

sync
```

For a fresh text-only installation, substitute
`BOOTX64.tui.EFI` as the source executable.

These commands preserve existing files.

## Firmware

Register the executable using your firmware boot manager
or an appropriate operating system utility.

The firmware executable path is

```text
\EFI\SIOS\BOOTX64.EFI
```

On Linux, inspect existing boot entries with

```bash
sudo efibootmgr -v
```

The following example assumes that the EFI System Partition
is partition 1 on `/dev/nvme0n1`.

Verify the device and partition number before executing it.

```bash
sudo efibootmgr --create-only \
    --disk /dev/nvme0n1 \
    --part 1 \
    --label "SIOS Bootloader" \
    --loader '\EFI\SIOS\BOOTX64.EFI'
```

Select SIOS manually from the firmware boot menu for
the first test.

## Boot

Select the desired operating system and press Enter.

After Linux starts, verify the boot environment.

```bash
cat /proc/cmdline
findmnt /
cat /sys/firmware/efi/fw_platform_size
sudo efibootmgr -v
```

A 64-bit UEFI system should report a firmware platform
size of 64.

## Troubleshooting

### Firmware refuses to start SIOS

Check the firmware architecture, Secure Boot configuration,
EFI executable integrity and registered boot path.

### Configuration cannot be loaded

Verify that `/EFI/SIOS/cfg/config.sios` exists on the same
volume as the running executable.

### Linux cannot mount its root filesystem

Verify the root filesystem UUID, kernel arguments and
initramfs images.

Encrypted filesystems, logical volumes and Btrfs subvolumes
may require additional kernel parameters.

### Graphical initialization fails

Try the dedicated text-only executable.

A working firmware text console is required.

### Boot manifest verification fails

Verify that your installed executable contains the correct
public key and that all signed components match the manifest.

Review unexpected changes before generating a replacement
manifest.

### Recovery

Use an alternative working boot entry and restore the
previous executable and configuration from your backup.