# llanoctl

> **Language / Язык:** [Русский](README.ru.md) | English

Unofficial open-source Linux utility (GUI + CLI) for controlling the **llano v12 Ultra** laptop cooling pad over USB HID.

> **Disclaimer:** This is an independent, unofficial project. It is not affiliated with, endorsed by, or associated with llano.

## Status

Work in progress. The USB HID protocol has been reverse-engineered and documented, and the `llano-protocol` crate is implemented and test-verified. The transport layer, GUI, and CLI are currently under development.

## Architecture

- [`llano-protocol`](crates/llano-protocol) — `#![no_std]` USB HID protocol codec and domain types *(implemented)*
- `llano-transport` — synchronous HID transport layer (`hidapi`) *(planned)*
- `llano-gui` — desktop graphical interface *(planned)*
- `llanoctl` — unified binary: GUI by default, CLI subcommands for scripting *(planned)*

## Documentation

- [USB HID Protocol Specification (EN)](docs/protocol.md)
- [Спецификация протокола USB HID (RU)](docs/protocol.ru.md)
- [`llano-protocol` Documentation (EN)](crates/llano-protocol/README.md)
- [Документация `llano-protocol` (RU)](crates/llano-protocol/README.ru.md)

## License

Licensed under the [MIT License](LICENSE).