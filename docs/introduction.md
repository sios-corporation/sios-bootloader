# SIOS Bootloader

## Introduction

SIOS Bootloader is an independent open-source x86_64 UEFI
bootloader developed by SIOS Corporation.

Written in Rust and architecture-specific assembly, SIOS
provides a configurable pre-boot environment with native
Linux kernel execution and EFI application chainloading.

The project implements its own memory management,
rendering infrastructure, software compositor and user interface.

Version 2.5.0 introduces SIOS Moonrise, a software compositor
designed to reduce unnecessary rendering operations in the
pre-boot environment.

The bootloader has been tested across multiple physical
machines and virtualized UEFI environments.

## Guides

- [Installation and upgrades](https://sios-corporation.github.io/sios-bootloader/docs/installation.html)
- [Boot configuration](https://sios-corporation.github.io/sios-bootloader/docs/configuration.html)
- [Runtime architecture](https://sios-corporation.github.io/sios-bootloader/docs/architecture.html)
- [Releases](https://sios-corporation.github.io/sios-bootloader/releases.html)

## Features

### Boot management

- Native Linux kernel execution.
- Linux EFI stub support.
- EFI application chainloading.
- Multiple boot entries.
- Automatic boot countdown.
- Multiple initrd images.
- Configurable kernel command lines.

### Graphics

- SIOS Moonrise software compositor.
- Incremental framebuffer updates.
- Automatic damage tracking.
- Graphical user interface.
- Dedicated text-mode interface.
- GOP and UGA support.
- Automatic display fallback.

### Firmware

- GPT partition discovery.
- UEFI filesystem access.
- Physical memory management.
- ACPI integration.
- Native Linux boot parameter preparation.
- Optional Secure Boot verification.

### Keyboard controls

| Key | Action |
|---|---|
| ↑ | Select previous entry |
| ↓ | Select next entry |
| Enter | Boot selected entry |
| Esc | Cancel automatic boot |

## Requirements

| Component | Requirement |
|---|---|
| Processor | x86_64 |
| Firmware | 64-bit UEFI |
| Storage | Firmware-accessible filesystem |
| Graphics | GOP or UGA |
| Text mode | Functional UEFI console |
| Native Linux | Compatible x86_64 bzImage |

Graphical output is optional when a functional UEFI
text console is available.

Official prebuilt binaries require firmware settings
that permit unsigned EFI applications.

Legacy BIOS execution is currently unsupported.