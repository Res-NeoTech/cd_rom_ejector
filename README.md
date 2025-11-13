# CD-ROM Ejector
## Info
**Author:** NeoTech

**Version:** 1.0.0

**Platform:** Windows

**License:** MIT

Rust-based program that ejects **CD-ROM** tray. The program does it in a loop, so the tray is always ejected.
## Functioning
The application works in tray(in background). It uses Windows low-level APIs to eject the cd tray. The only way to stop the app is by closing it via Windows Task Manager.

## Commands

```shell
cargo run # to run the project.
```

```shell
cargo build # to build the project in the development mode.
```

```shell
cargo build --release # to build the project in the release mode(recommended if you'll distribute the program).
```