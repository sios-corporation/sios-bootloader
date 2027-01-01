# Boot Configuration

## Overview

SIOS reads its configuration from the same volume as
the running EFI executable.

The configuration path is

```text
/EFI/SIOS/cfg/config.sios
```

The configuration uses a declarative UTF-8 format.

Graphical and text interfaces share the same configuration.

## Example

```text
boot {
    default: 1

    timeout {
        id: "boot-timeout"
        duration: 15s
        text: "Boot in {timeout}s"
    }

    entry {
        id: 1
        type: linux
        text: "Arch Linux"
        button: "arch-linux"

        volume: "self"

        kernel: "/vmlinuz-linux"
        initrd: "/initramfs-linux.img"

        root-uuid: "01234567-89ab-4cde-8123-456789abcdef"

        args: "rw loglevel=3 quiet"
    }

    entry {
        id: 2
        type: efi
        text: "Windows Boot Manager"
        button: "windows"

        volume: "auto"

        image: "/EFI/Microsoft/Boot/bootmgfw.efi"
    }
}
```

Replace the example UUID and paths before booting.

## Entries

Each entry defines an independently selectable boot target.

| Field | Description |
|---|---|
| `id` | Unique numeric entry identifier |
| `type` | Execution backend |
| `text` | Visible menu label |
| `button` | Unique interface binding |
| `volume` | Storage volume selector |
| `kernel` | Native Linux kernel path |
| `initrd` | Initial RAM disk path |
| `image` | EFI executable path |
| `root-uuid` | Root filesystem UUID |
| `args` | Kernel command line or EFI load options |

Every entry requires `id`, `type`, `text` and `button`.

Entry identifiers and button bindings must be unique.

Paths must be absolute and use forward slashes.

Empty path components, backslashes and directory traversal
components are rejected.

## Targets

### Native Linux

```text
entry {
    id: 1
    type: linux
    text: "Linux"
    button: "linux"

    volume: "self"

    kernel: "/vmlinuz-linux"
    initrd: "/initramfs-linux.img"

    root-uuid: "01234567-89ab-4cde-8123-456789abcdef"

    args: "rw quiet"
}
```

Native Linux execution uses the x86 Linux boot protocol.

The loader prepares the kernel, initial RAM disk, command
line, memory map and boot parameters before transferring
execution to Linux.

### Multiple initrd images

Repeated `initrd` fields are processed in declaration order.

```text
initrd: "/amd-ucode.img"
initrd: "/initramfs-linux.img"
```

All initrd images are loaded from the selected kernel volume.

### Linux EFI stub

```text
entry {
    id: 2
    type: stub
    text: "Linux EFI Stub"
    button: "linux-stub"

    volume: "self"

    image: "/EFI/Linux/linux.efi"

    args: "rw quiet"
}
```

The EFI stub backend executes an EFI-compatible Linux image
through firmware image services.

The `kernel` and `initrd` fields are unavailable for this
entry type.

### EFI chainloading

```text
entry {
    id: 3
    type: efi
    text: "Windows Boot Manager"
    button: "windows"

    volume: "auto"

    image: "/EFI/Microsoft/Boot/bootmgfw.efi"
}
```

The EFI backend starts a compatible EFI application.

### Secure Boot restrictions

When Secure Boot is enabled, SIOS requires a valid boot
manifest and applies additional execution restrictions.

- Native Linux components must match the signed manifest.
- Linux EFI stub entries are blocked.
- EFI chainloading with custom load options is blocked.
- EFI applications remain subject to firmware verification.

## Volumes

The volume selector determines where SIOS searches for
boot files.

### Self volume

```text
volume: "self"
```

Selects the volume containing the running bootloader.

This is the default selector.

### Automatic discovery

```text
volume: "auto"
```

Searches firmware-accessible volumes for the requested file.

Ambiguous matches are rejected.

### GPT partition UUID

```text
volume: "PARTUUID=00112233-4455-6677-8899-aabbccddeeff"
```

Selects a GPT partition using its unique partition GUID.

The partition UUID identifies a partition independently
of its filesystem UUID.

The current `sios-sign` utility does not resolve explicit
PARTUUID mappings.

Use `volume: "self"` for signed native Linux entries.

## Root

The `root-uuid` field accepts a filesystem UUID without
the `UUID=` prefix.

```text
root-uuid: "01234567-89ab-4cde-8123-456789abcdef"
```

SIOS constructs the corresponding kernel argument.

```text
root=UUID=01234567-89ab-4cde-8123-456789abcdef
```

Additional arguments are appended to the command line.

```text
args: "rw loglevel=3 quiet"
```

The resulting command line is

```text
root=UUID=01234567-89ab-4cde-8123-456789abcdef rw loglevel=3 quiet
```

An existing `root=` argument must not be combined with
the `root-uuid` field.

For a manually constructed command line, omit `root-uuid`.

## Timeout

The automatic boot countdown is shared between graphical
and text interfaces.

```text
default: 1

timeout {
    id: "boot-timeout"
    duration: 15s
    text: "Boot in {timeout}s"
}
```

| Field | Description |
|---|---|
| `default` | Default entry identifier |
| `id` | Optional timeout panel identifier |
| `duration` | Countdown duration in seconds |
| `text` | Countdown template |

The template must contain exactly one `{timeout}` placeholder.

The timeout identifier must differ from all button identifiers.

A nonzero timeout requires a valid default entry.

Automatic boot can be disabled using

```text
timeout: 0s
```

## Limits

| Resource | Maximum |
|---|---|
| Configuration size | 64 KiB |
| Boot entries | 128 |
| Initrd images per entry | 16 |
| Native kernel size | 128 MiB |
| Combined initrd size | 512 MiB |
| Timeout template | 200 bytes |
| Timeout identifier | 64 bytes |
| Root UUID field | 128 bytes |
| Timeout duration | 65535 seconds |