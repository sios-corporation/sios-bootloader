# Runtime Architecture

## Overview

SIOS Bootloader is structured as a collection of independent
subsystems responsible for firmware interaction, storage
discovery, rendering, boot management and operating system
execution.

The bootloader executes as a Rust `no_std` UEFI application
with architecture-specific assembly routines.

Version 2.5.0 introduces a workspace-based graphics architecture
with independent rendering and composition crates.

## Pipeline

The native Linux boot process consists of the following stages.

1. UEFI runtime initialization.
2. Firmware protocol discovery.
3. Storage and partition discovery.
4. Secure Boot state detection.
5. Configuration loading and verification.
6. Boot manager initialization.
7. Display initialization.
8. Boot entry selection.
9. Kernel and initrd loading.
10. Boot component verification when enabled.
11. Physical memory placement.
12. Linux boot parameter preparation.
13. Transition page table construction.
14. Final UEFI memory map acquisition.
15. ExitBootServices.
16. Architecture-specific kernel handoff.

The EFI chainloading backend follows a separate execution path
through firmware image services.

## Display

SIOS provides a software graphics stack operating entirely
within the pre-boot environment.

### Display selection

The graphical build attempts the following backends in order.

| Priority | Backend | Interface |
|---|---|---|
| 1 | GOP | Graphics Output Protocol |
| 2 | UGA | Universal Graphics Adapter |
| 3 | TUI | UEFI text console |

The dedicated `force-tui` build uses the firmware text console
directly.

### SIOS Render

The `sios-render` crate provides the low-level graphics
infrastructure.

Its responsibilities include:

- Framebuffer management.
- Software rasterization.
- Pixel operations.
- Rectangle drawing.
- Rounded geometry.
- Line and circle rendering.
- Text rendering.
- Color blending.
- Clipping.
- Dirty span tracking.
- GOP and UGA presentation.

Rendering operations modify a software framebuffer before
presentation through the active firmware graphics backend.

Dirty spans are tracked to reduce unnecessary framebuffer
transfers.

### SIOS Moonrise

Moonrise is an independent software compositor designed for
the firmware execution environment.

The compositor maintains information about previously
presented layers and compares them with the current scene.

When a layer changes, Moonrise determines which regions
require repainting.

The compositor supports:

- Incremental scene comparison.
- Automatic damage tracking.
- Layer-based composition.
- Opaque coverage detection.
- Region clipping.
- Partial scene reconstruction.
- Skipping unchanged frames.

A changed countdown digit can be rendered independently
of the surrounding menu.

Moving or removing a layer invalidates the affected regions,
allowing underlying content to be restored.

### User interface

The UI subsystem provides a higher-level interface for
constructing and managing graphical scenes.

It separates element state, layout computation, style,
painting and composition.

Application code updates interface elements through the UI
API. Rendering and composition determine the affected regions.

The layout engine supports fixed dimensions, available-space
distribution, padding, gaps and directional layouts.

### Framebuffer memory

The software framebuffer uses four bytes per pixel.

| Resolution | Pixel buffer |
|---|---|
| 1280 × 720 | 3.52 MiB |
| 1280 × 800 | 3.91 MiB |
| 1920 × 1080 | 7.91 MiB |
| 2560 × 1440 | 14.06 MiB |
| 3840 × 2160 | 31.64 MiB |

These values describe the pixel buffer only.

Additional memory is used by the executable, firmware
allocations, dirty tracking structures, scene data and
other runtime components.

The text-only interface avoids allocating the graphical
software framebuffer.

### Serial diagnostics

The active display backend is reported through serial output.

```text
[VIDEO] GOP 1920x1080
```

```text
[VIDEO] UGA 1024x768
```

```text
[VIDEO] TUI
```

## Backends

### Native Linux

The native backend loads an x86_64 Linux bzImage and
prepares the execution environment using the Linux
x86 boot protocol.

### Linux EFI stub

The EFI stub backend executes an EFI-compatible Linux image
through UEFI image services.

### EFI chainloading

The chainloading backend starts another compatible EFI
application through firmware image services.

### Secure Boot

SIOS supports custom Secure Boot installations through
two verification stages.

The firmware validates the signed EFI executable according
to its configured trust policy.

SIOS independently verifies its boot manifest using an
embedded Ed25519 public key.

The manifest covers:

- Configuration digest.
- Native Linux entry identifier.
- Kernel digest.
- Combined initrd digest.
- Kernel command line.

The signing utility runs under Linux.

Private signing keys are not required by the bootloader
during normal execution.

When firmware Secure Boot is disabled, the optional
manifest verification path is inactive.

## Memory

The memory subsystem provides physical page allocation,
address validation and architecture-specific paging.

Its responsibilities include:

- Conventional memory discovery.
- Physical address range management.
- Reserved memory tracking.
- Aligned page allocation.
- Kernel memory placement.
- Initrd memory placement.
- Transition page table allocation.
- Linux E820 memory map generation.

The paging subsystem supports four-level and five-level
x86_64 paging structures.

The native Linux backend validates the prepared memory
layout before transferring execution.

## Compatibility

Native Linux execution requires a compatible x86_64
bzImage implementing Linux boot protocol 2.12 or newer.

The loader validates required header fields, image size,
64-bit execution support and memory placement constraints.

Protocol version 2.14 is interpreted using 2.13 semantics.

Newer protocol versions are evaluated according to their
available capabilities and required fields.

## Handoff

The native Linux backend prepares the kernel execution
environment before terminating UEFI boot services.

The handoff infrastructure includes:

- Linux boot parameters.
- Command-line storage.
- Initial RAM disk placement.
- E820 memory map.
- Extended setup data.
- EFI System Table information.
- ACPI RSDP address.
- Transition page tables.
- Execution stack.
- Kernel entry point.

After successful ExitBootServices execution,
architecture-specific assembly transfers control to Linux.

## EFI Fix

The EFI handoff infrastructure preserves access to firmware
information required during early Linux initialization.

The transition mappings maintain access to relevant EFI
system and configuration tables.

The loader passes EFI memory map information, descriptor
size and firmware addresses through the Linux boot parameters.

This infrastructure supports early EFI initialization
and access to firmware configuration information.

## Modules

| Path | Responsibility |
|---|---|
| `crates/sios-render/` | Rendering and framebuffer infrastructure |
| `crates/sios-moonrise/` | Software composition and damage tracking |
| `src/boot/config/` | Configuration processing |
| `src/boot/efi/` | EFI execution |
| `src/boot/storage/` | Storage discovery |
| `src/boot/x86_64/asm/` | Architecture-specific assembly |
| `src/boot/x86_64/linux/` | Linux boot protocol |
| `src/boot/x86_64/memory/` | Physical memory and paging |
| `src/boot/x86_64/uefi/` | UEFI memory integration |
| `src/firmware/` | Firmware protocol handling |
| `src/input/` | Input processing |
| `src/runtime/` | Runtime orchestration |
| `src/runtime/menu/` | Boot menu presentation |
| `src/runtime/native/` | Native Linux execution |
| `src/runtime/secure.rs` | Secure Boot verification |
| `src/policy.rs` | Boot manifest format |
| `src/tools/sign.rs` | Linux signing utility |
| `src/ui/` | User interface infrastructure |