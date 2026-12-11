# llanoctl

> **Язык / Language:** Русский | [English](README.md)

Неофициальная утилита с открытым исходным кодом для Linux (GUI + CLI) для управления охлаждающей подставкой **llano v12 Ultra** по USB HID.

> **Отказ от ответственности:** это независимый неофициальный проект. Он не связан с компанией llano и не поддерживается ею.

## Статус

В разработке. USB HID-протокол исследован и задокументирован, крейт `llano-protocol` реализован и покрыт тестами. Транспортный слой, GUI и CLI находятся в разработке.

## Архитектура

- [`llano-protocol`](crates/llano-protocol) — `#![no_std]`-кодек USB HID-протокола и доменные типы *(реализован)*
- `llano-transport` — синхронный транспортный слой HID (`hidapi`) *(в планах)*
- `llano-gui` — графический интерфейс рабочего стола *(в планах)*
- `llanoctl` — единый бинарник: GUI по умолчанию и CLI-подкоманды для скриптов *(в планах)*

## Документация

- [Спецификация протокола USB HID (RU)](docs/protocol.ru.md)
- [USB HID Protocol Specification (EN)](docs/protocol.md)
- [Документация `llano-protocol` (RU)](crates/llano-protocol/README.ru.md)
- [`llano-protocol` Documentation (EN)](crates/llano-protocol/README.md)

## Лицензия

Распространяется на условиях лицензии [MIT](LICENSE).