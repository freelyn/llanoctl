# llano-protocol

> **Язык / Language:** Русский | [English](README.md)

`no_std`-библиотека на Rust без аллокаций в куче, реализующая бинарный USB HID-протокол и доменные типы для управления охлаждающей подставкой **llano v12 Ultra** (VID `0x374A`, PID `0xB101`).

Подробные USB/HID-дескрипторы, особенности прошивки, перехваченные пакеты и кривые оборотов описаны в [спецификации протокола USB HID](../../docs/protocol.ru.md).

## Особенности

- **Совместимость с `no_std`:** без аллокаций в куче; подходит для embedded-устройств, демонов и CLI-утилит.
- **Типобезопасная модель протокола:** отклоняет выход скорости вентилятора за допустимый предел (`> 100%`) и некорректные байты скорости анимации (`0x04..=0xFF`), которые прошивка не ограничивает аппаратно.
- **Валидированное кадрирование:** `Frame` гарантирует корректность 8-байтовой контрольной суммы (обратный код) на этапе создания.
- **Чёткое разделение состояния:** `DeviceSettings` описывает изменяемый 6-байтовый блок настроек, общий для команд хоста и ответов устройства, а `DeviceState` добавляет доступный только для чтения `ControlMode`, сообщаемый прошивкой.
- **Удобство для CLI:** реализации `Display` и регистронезависимого `FromStr` без аллокаций в куче.

## Идентификаторы USB HID

| Константа | Значение | Описание |
| --- | --- | --- |
| `USB_VENDOR_ID` | `0x374A` | USB Vendor ID (`HOLTEK`) |
| `USB_PRODUCT_ID` | `0xB101` | USB Product ID (`USB-HID AP`) |
| `HID_USAGE_PAGE` | `0xFF00` | Пользовательская HID Usage Page |
| `HID_USAGE` | `0x01` | HID Usage коллекции верхнего уровня (`Application`) |

## Структура кадра протокола

Обмен данными выполняется 8-байтовыми кадрами через USB HID Feature Report (`SET_REPORT` / `GET_REPORT`). Байт 7 содержит побитовое отрицание суммы байтов `0..=6` по модулю 256 (`!wrapping_sum(payload)`).

| Байт | Хост → Устройство (`encode`) | Устройство → Хост (`decode`) | Примечания |
| --- | --- | --- | --- |
| `0` | `Command` (`0x00` / `0x01`) | `ControlMode` (`0x80` / `0x88`) | `0x80` формирует опциональный кадр запроса (`query()`) |
| `1` | `FanPercent` (`0..=100`) | `FanPercent` (`0..=100`) | `0..=1%` = `300 RPM` (не останавливает вентилятор); `2..=100%` = `300 + 25 * %` |
| `2` | `PowerState` (`0x00` / `0x01`) | `PowerState` (`0x00` / `0x01`) | Питание устройства (инвертировано): `0x00` = Вкл, `0x01` = Выкл |
| `3` | `RgbState` (`RGBSTAT`) | `RgbState` (`RGBSTAT`) | Бит 7: `0` = вкл, `1` = выкл; биты `1..=0`: `RgbEffect` |
| `4` | `ColorPreset` (`0x00..=0x04`) | `ColorPreset` (`0x00..=0x04`) | Применяется только для `Solid` и `Breathing` |
| `5` | `AnimationSpeed` (`0x00..=0x03`) | `AnimationSpeed` (`0x00..=0x03`) | Инвертированная шкала: `0x00` = Fastest, `0x03` = Slowest |
| `6` | `Brightness` (`0x00..=0xFF`) | `Brightness` (`0x00..=0xFF`) | Полный аппаратный диапазон; не зависит от `RgbState::enabled` |
| `7` | Контрольная сумма | Контрольная сумма | `!wrapping_sum(bytes[0..7])` |

> **Примечание о транспортном уровне:** `llano-protocol` намеренно работает только с 8-байтовым кадром протокола. Добавление и удаление ведущего байта HID `Report ID = 0x00` для 9-байтовых буферов `hidapi` является задачей транспортного слоя.

## Быстрый старт

```rust
use llano_protocol::{
    Command, ControlMode, DeviceState, FanPercent, Frame, decode, encode, query,
};

fn main() -> Result<(), llano_protocol::Error> {
    // Опционально: сформировать кадр запроса (повторяет цикл опроса официального ПО;
    // прямой GET_REPORT работает и без предварительной отправки этого пакета).
    let query_frame = query();
    assert_eq!(
        query_frame.to_bytes(),
        [0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F]
    );

    // 1. Проверяем и декодируем 8-байтовый ответ GET_REPORT (после удаления Report ID 0x00).
    let raw_response = [0x88, 0x01, 0x00, 0x82, 0x04, 0x03, 0x14, 0xD9];
    let frame = Frame::from_packet(raw_response)?;
    let DeviceState {
        control_mode,
        mut settings,
    } = decode(frame)?;
    assert_eq!(control_mode, ControlMode::Manual);

    // 2. При необходимости возвращаем управление хосту, меняем поле и кодируем кадр.
    let command = match control_mode {
        ControlMode::Host => Command::Update,
        ControlMode::Manual => Command::SetHostControl,
    };
    settings.fan_percent = FanPercent::new(50)?;
    let out = encode(command, settings);
    assert_eq!(
        out.to_bytes(),
        [0x01, 0x32, 0x00, 0x82, 0x04, 0x03, 0x14, 0x2F]
    );

    Ok(())
}
```

## Примеры и проверка

```bash
# Запуск примеров
cargo run -p llano-protocol --example read_modify_write
cargo run -p llano-protocol --example parse_and_encode

# Запуск тестов, проверка rustdoc и clippy
cargo test -p llano-protocol
RUSTDOCFLAGS="-D warnings" cargo doc -p llano-protocol --no-deps
cargo clippy -p llano-protocol --all-targets
```

## Лицензия

Распространяется на условиях лицензии [MIT](../../LICENSE).