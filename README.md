# SigmaOS-live-iso

> **Status: scaffold stub.** This repository holds a generated stub kept
> for registry/history purposes (`COMPONENT.toml` marks it
> `consolidated`/archived). The working ISO pipeline lives in
> [`SigmaOS-ISO`](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)
> (`iso/archiso/` + `iso/debian-live/`, `scripts/build_*.sh`, QEMU e2e,
> rolling releases). Do not build new work here — extend `SigmaOS-ISO`.

SigmaOS Live ISO Generation & Media Creation (original scope: bootable
ISO image builder and QEMU smoke-test runner).

- **Category:** DevOps
- **Engine:** release_tool
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — the real ISO pipeline (both tracks)
- [SigmaOS-live-environment](https://github.com/AaryanSinghChauhan09/SigmaOS-live-environment) — live-boot detection
- [SigmaOS-live-usb-builder](https://github.com/AaryanSinghChauhan09/SigmaOS-live-usb-builder) — live USB flashing
