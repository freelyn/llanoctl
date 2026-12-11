# llanoctl

Unofficial open-source Linux utility (GUI + CLI) for controlling the **Llano v12 Ultra** laptop cooling pad over USB HID.

> **Disclaimer:** This is an independent, unofficial project. It is not affiliated with, endorsed by, or associated with Llano.

## Status

Work in progress. The USB HID protocol has been reverse-engineered and documented; workspace crates are currently under active development.

## Planned Architecture

- `llano-protocol` — `#![no_std]` USB HID protocol codec and types
- `llano-transport` — synchronous HID transport layer (`hidapi`)
- `llano-gui` — desktop graphical interface
- `llanoctl` — unified binary (GUI by default, CLI subcommands for scripting)

## Documentation

- [USB HID Protocol Specification (EN)](docs/protocol.md)
- [Спецификация протокола USB HID (RU)](docs/protocol.ru.md)

## License

Licensed under the [MIT License](LICENSE).
