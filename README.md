<p align="center">
    <img
        src="https://sios-corporation.github.io/sios-bootloader/assets/bootloader-logo.png"
        width="300"
        alt="SIOS Bootloader"
    >
</p>

<h1 align="center">SIOS Bootloader</h1>

<p align="center">
    <strong>Independent Open-Source UEFI Bootloader</strong>
</p>

<p align="center">
    Native Linux Boot • EFI Chainloading • Moonrise • Secure Boot
</p>

<p align="center">
    <img src="https://img.shields.io/github/v/release/sios-corporation/sios-bootloader?style=for-the-badge&color=a78bfa" alt="Release">
    <img src="https://img.shields.io/badge/Rust-2024-e78a4e?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/Architecture-x86__64-8973de?style=for-the-badge" alt="Architecture">
    <img src="https://img.shields.io/badge/Firmware-UEFI-7089cf?style=for-the-badge" alt="Firmware">
    <img src="https://img.shields.io/badge/License-GPL--3.0-8056cf?style=for-the-badge" alt="License">
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Environment-no__std-a78bfa?style=flat-square" alt="no_std">
    <img src="https://img.shields.io/badge/GOP-Supported-83ddb1?style=flat-square" alt="GOP">
    <img src="https://img.shields.io/badge/UGA-Supported-83ddb1?style=flat-square" alt="UGA">
    <img src="https://img.shields.io/badge/TUI-Supported-83ddb1?style=flat-square" alt="TUI">
    <img src="https://img.shields.io/github/downloads/sios-corporation/sios-bootloader/total?style=flat-square&color=8973de" alt="Downloads">
</p>

<p align="center">
    <a href="https://sios-corporation.github.io/sios-bootloader/">Website</a>
    ·
    <a href="https://sios-corporation.github.io/sios-bootloader/docs/">Documentation</a>
    ·
    <a href="https://sios-corporation.github.io/sios-bootloader/docs/installation.html">Installation</a>
    ·
    <a href="https://github.com/sios-corporation/sios-bootloader/releases">Releases</a>
</p>

---

## Overview

SIOS Bootloader is an independent, open-source x86_64 UEFI
bootloader written in Rust and architecture-specific assembly.

It provides native Linux kernel execution, EFI application
chainloading, physical memory management, storage discovery
and a configurable graphical boot environment.

SIOS operates in a `no_std` environment and implements its own
rendering infrastructure, software compositor and user interface.

## SIOS Bootloader 2.5.0 — Moonrise

> Before the kernel, there is light.

Version 2.5.0 represents one of the most significant architectural
updates in the project's history.

The release introduces an independent software compositor,
a redesigned rendering architecture, incremental interface
updates and optional Secure Boot infrastructure.

### Major changes

- SIOS Moonrise software compositor.
- Independent rendering crate.
- Automatic damage tracking.
- Incremental framebuffer updates.
- Layer composition and occlusion detection.
- Redesigned UI architecture.
- Dedicated text-only executable.
- Optional boot manifest verification.
- Expanded hardware testing.
- Internal architecture improvements.

## Screenshots

### Graphical Boot Menu

![Graphical boot menu](assets/boot-menu.png)

### Text Mode

![Text boot menu](assets/tui-boot-menu.png)

### Native Linux Boot

![Native Linux boot](assets/boot-test.png)

## Features

### Boot Management

- Native x86_64 Linux kernel execution.
- Linux EFI stub execution.
- EFI application chainloading.
- Multiple boot entries.
- Configurable automatic boot.
- Multiple initrd images.
- Custom kernel command lines.
- Root filesystem UUID support.

### Firmware and Storage

- UEFI filesystem access.
- GPT partition discovery.
- Block device enumeration.
- Storage volume selection.
- ACPI RSDP discovery.
- EFI System Table preservation.
- UEFI memory map handling.

### Memory Management

- Physical page allocation.
- Kernel and initrd placement.
- Four-level paging.
- Five-level paging support.
- E820 memory map generation.
- Transition page tables.
- Native Linux execution handoff.

### Graphics

- SIOS Moonrise compositor.
- Buffered software rendering.
- Automatic damage tracking.
- Incremental text updates.
- Layer-based composition.
- GOP and UGA output.
- UEFI text console fallback.
- Custom interface widgets.

## SIOS Moonrise

Moonrise is a software compositor designed for the pre-boot
environment.

It compares the current scene with the previous frame,
identifies changed regions and schedules the necessary
rendering operations.

When a countdown digit changes, Moonrise can update only
the affected portion of the label.

Unchanged scenes can skip framebuffer presentation entirely.

The graphical infrastructure is separated into two crates.

| Crate | Responsibility |
|---|---|
| `sios-render` | Rasterization, framebuffer management and display backends |
| `sios-moonrise` | Composition, layer management and damage tracking |

## Hardware Compatibility

SIOS is designed for x86_64 systems with compatible 64-bit
UEFI firmware.

The bootloader has been tested on multiple physical machines
with different hardware configurations and in QEMU with OVMF.

| Component | Requirement |
|---|---|
| Architecture | x86_64 |
| Firmware | 64-bit UEFI |
| Display | GOP, UGA or functional UEFI text console |
| Storage | Firmware-accessible filesystem |
| Linux | Compatible x86_64 bzImage |

Legacy BIOS execution is currently unsupported.

## Secure Boot

SIOS provides optional Secure Boot support for custom builds.

The implementation supports EFI executable signing and
Ed25519-based verification of native Linux boot components.

The signing infrastructure includes:

- Boot configuration verification.
- Linux kernel integrity verification.
- Combined initrd verification.
- Kernel command-line verification.
- Dedicated `sios-sign` utility.

Official prebuilt EFI binaries are unsigned and intended
for systems with Secure Boot disabled.

See the [installation guide](docs/installation.md)
for custom Secure Boot builds.

## Downloads

Download the latest version from
[GitHub Releases](https://github.com/sios-corporation/sios-bootloader/releases/latest).

| File | Description |
|---|---|
| `BOOTX64.EFI` | Graphical bootloader with text fallback |
| `BOOTX64.tui.EFI` | Dedicated text-only bootloader |
| `config.sios` | Example configuration |
| `SHA256SUMS` | File checksums |

Verify the downloaded files before installation.

```bash
sha256sum -c SHA256SUMS
```

## Installation

Install the selected executable and configuration on the
EFI System Partition.

```text
EFI/
└── SIOS/
    ├── BOOTX64.EFI
    └── cfg/
        └── config.sios
```

The text-only executable must also be installed under
the name `BOOTX64.EFI`.

Replace the example configuration with values appropriate
for your operating system.

Keep an alternative working boot entry during installation
and upgrades.

Read the [installation guide](docs/installation.md)
before modifying your boot environment.

## Keyboard Controls

| Key | Action |
|---|---|
| ↑ | Previous entry |
| ↓ | Next entry |
| Enter | Boot selected entry |
| Esc | Cancel automatic boot |

## Project Architecture

| Directory | Responsibility |
|---|---|
| `crates/sios-render/` | Graphics and framebuffer management |
| `crates/sios-moonrise/` | Software composition |
| `src/boot/` | Boot management |
| `src/boot/config/` | Configuration parsing |
| `src/boot/efi/` | EFI execution |
| `src/boot/storage/` | Storage discovery |
| `src/boot/x86_64/` | Architecture-specific infrastructure |
| `src/boot/x86_64/asm/` | Assembly routines |
| `src/boot/x86_64/linux/` | Linux boot protocol |
| `src/boot/x86_64/memory/` | Memory management and paging |
| `src/boot/x86_64/uefi/` | Firmware memory integration |
| `src/firmware/` | Firmware protocols |
| `src/input/` | Input processing |
| `src/runtime/` | Runtime orchestration |
| `src/runtime/native/` | Native Linux preparation |
| `src/ui/` | Layout, scenes and widgets |
| `src/tools/` | Signing utilities |
| `tools/` | Build and release scripts |

## Building from Source

### Requirements

- Current stable Rust toolchain.
- Cargo.
- Rustup.
- x86_64 UEFI compilation target.

### Clone

```bash
git clone https://github.com/sios-corporation/sios-bootloader.git
cd sios-bootloader
```

### Install the target

```bash
rustup target add x86_64-unknown-uefi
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

Both commands produce the same output path.

```text
target/x86_64-unknown-uefi/release/sios-bootloader.efi
```

### Release builds

```bash
bash tools/release.sh
```

### Tests

```bash
cargo test --locked --workspace --all-features
```

## Documentation

- [Introduction](docs/introduction.md)
- [Installation](docs/installation.md)
- [Configuration](docs/configuration.md)
- [Architecture](docs/architecture.md)

## Contributing

Contributions, issue reports and hardware compatibility
reports are welcome.

When reporting a boot issue, include the bootloader version,
hardware configuration, firmware version, selected boot target,
display backend and relevant serial output.

Remove sensitive information before publishing diagnostic logs.

## Maintainer

Developed and maintained by
[n3rz4s](https://github.com/n3rz4s).

An open-source project by
[SIOS Corporation](https://sios-corporation.github.io/).

## License

SIOS Bootloader is distributed under the
[GNU General Public License v3.0](LICENSE).