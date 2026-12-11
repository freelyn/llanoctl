# llano v12 Ultra Protocol

> **Language / Язык:** [Русский](protocol.ru.md) | English

USB HID protocol specification for controlling the **llano v12 Ultra** laptop cooler.

## Table of Contents

- [Device Identification (USB / HID)](#device-identification-usb--hid)
  - [Low-Level Transport (USB Control Transfer)](#low-level-transport-usb-control-transfer)
- [Interaction Model](#interaction-model)
- [HID Feature Report](#hid-feature-report)
  - [Packet Structure](#packet-structure)
  - [Byte 0: `CMD`](#byte-0-cmd)
  - [Byte 1: `FAN`](#byte-1-fan)
  - [Byte 2: `PWR`](#byte-2-pwr)
  - [Byte 3: `RGBSTAT`](#byte-3-rgbstat)
  - [Byte 4: `COLOR_PRESET`](#byte-4-color_preset)
  - [Byte 5: `ANIM_SPEED`](#byte-5-anim_speed)
  - [Byte 6: `BRIGHTNESS`](#byte-6-brightness)
  - [Byte 7: `CSUM`](#byte-7-csum)
  - [State Polling](#state-polling)
  - [Captured Packet Examples](#captured-packet-examples)
- [RPM Mode Presets](#rpm-mode-presets)
- [Acknowledgments](#acknowledgments)
- [Disclaimer and License](#disclaimer-and-license)

---

## Device Identification (USB / HID)

The following descriptors are used to discover and open the cooling pad interface via `hidapi` (verified via `lsusb -v` and the HID Report Descriptor):

| Parameter                        |     Value      | Description                                                   |
| :------------------------------- | :------------: | :------------------------------------------------------------ |
| **Vendor ID (`VID`)**            |    `0x374A`    | Vendor identifier (`HOLTEK`)                                  |
| **Product ID (`PID`)**           |    `0xB101`    | Product identifier (`USB-HID AP`)                             |
| **Device Release (`bcdDevice`)** |    `16.02`     | Device revision in the USB descriptor                         |
| **Usage Page**                   |    `0xFF00`    | HID Usage Page (`Vendor Defined`)                             |
| **Usage**                        |     `0x01`     | Top-level collection usage (`Application`)                    |
| **Interface Number**             |      `0`       | Single USB HID interface on the device (`bNumInterfaces = 1`) |
| **Manufacturer String**          |   `"HOLTEK"`   | Manufacturer string from USB descriptor (`iManufacturer = 1`) |
| **Product String**               | `"USB-HID AP"` | Product name from USB descriptor (`iProduct = 2`)             |
| **Serial Number (`iSerial`)**    | `0` _(absent)_ | No serial number is defined in the USB descriptor             |

> [!NOTE]
>
> - The `374A:B101` (`HOLTEK USB-HID AP`) pair is standard for Holtek USB bridge controllers. When scanning for the device on a system, it is recommended to additionally match `Usage Page` (`0xFF00`), `Usage` (`0x01`), or `bcdDevice` (`16.02`).
> - The 47-byte HID Report Descriptor defines three reports without a `Report ID`: `Input` (64 bytes, `Usage 0x02`), `Output` (64 bytes, `Usage 0x03`), and `Feature` (8 bytes, `Usage 0x04`). Control commands exclusively use the **8-byte `Feature Report`**.
> - The device does not expose a serial number (`iSerial = 0`) and provides no HID commands to read firmware version information.

### Low-Level Transport (USB Control Transfer)

Communication uses USB HID Class control transfers with no numbered report (`Report ID = 0x00`):

| Operation        | `bmRequestType` | `bRequest` | `wValue` | `wIndex` | `wLength` | Description                 |
| :--------------- | :-------------: | :--------: | :------: | :------: | :-------: | :-------------------------- |
| **`SET_REPORT`** |     `0x21`      |   `0x09`   | `0x0300` |  `0x00`  |    `8`    | Write 8-byte Feature Report |
| **`GET_REPORT`** |     `0xA1`      |   `0x01`   | `0x0300` |  `0x00`  |    `8`    | Read 8-byte Feature Report  |

---

## Interaction Model

The protocol does not provide commands for partial updates of individual fields—each `SET_REPORT` packet transmits the entire device state (`Byte 0..6`). To preserve existing settings when modifying a single parameter, use a **Read-Modify-Write** cycle (read → modify → write) and recalculate the checksum (`Byte 7`).

### Parameter Update Cycle

1. **Read:** Query the current device state (`GET_REPORT`).
2. **Modify:** Update the target fields (fan, lighting, power) and set [`Byte 0: CMD`](#byte-0-cmd):
   - `0x01` — to switch from manual mode (`0x88`) to host control (`0x80`) and apply all parameters, including fan speed ([`Byte 1: FAN`](#byte-1-fan));
   - `0x00` — to update parameters while already in host control mode (`0x80`), or to change only lighting/power while in manual mode (`0x88`).
3. **Checksum:** Calculate [`Byte 7: CSUM`](#byte-7-csum) over `Byte 0..6`.
4. **Write:** Send the constructed packet (`SET_REPORT`).
5. **Sync (optional):** Optionally issue a `GET_REPORT` (directly or after sending the query packet `00 80 00 00 00 00 00 00 7F`) to verify the applied state (see [State Polling](#state-polling)).

---

## HID Feature Report

- **Report ID:** Unused (for `hidapi`, prepend `0x00` as the first byte of the buffer).
- **Payload Size:** 8 bytes (total `hidapi` buffer is 9 bytes: `[0x00, B0, ..., B7]`).

### Packet Structure

| Byte        |         `0`          |         `1`          |         `2`          |             `3`              |                  `4`                   |                `5`                 |                `6`                 |          `7`           |
| :---------- | :------------------: | :------------------: | :------------------: | :--------------------------: | :------------------------------------: | :--------------------------------: | :--------------------------------: | :--------------------: |
| **Field**   | [`CMD`](#byte-0-cmd) | [`FAN`](#byte-1-fan) | [`PWR`](#byte-2-pwr) | [`RGBSTAT`](#byte-3-rgbstat) | [`COLOR_PRESET`](#byte-4-color_preset) | [`ANIM_SPEED`](#byte-5-anim_speed) | [`BRIGHTNESS`](#byte-6-brightness) | [`CSUM`](#byte-7-csum) |
| **Example** |        `0x00`        |        `0x32`        |        `0x00`        |            `0x00`            |                 `0x01`                 |               `0x01`               |               `0xFF`               |         `0xCD`         |

> **Example breakdown:** device powered on (`0x00`), fan at 50% (`0x32`), lighting on in `Solid` mode (`0x00`), color `Blue` (`0x01`), `Fast` animation speed (`0x01`), 100% brightness (`0xFF`), checksum `0xCD`.

---

### Byte 0: `CMD`

Command code when sending (`SET_REPORT`) and active control source flag when reading (`GET_REPORT`).

#### Host → Device (`SET_REPORT`)

|   Value    | Name                 | Description                                                                                                                                                            |
| :--------: | :------------------- | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **`0x00`** | **Update State**     | Updates device parameters. **In manual mode (`0x88`), applies only lighting and power changes while ignoring fan speed (`Byte 1: FAN`)**, leaving the status at `0x88` |
| **`0x01`** | **Set Host Control** | Switches the device from manual mode (`0x88`) to host control (`0x80`) and applies **all** packet parameters, including fan speed (`FAN`)                              |
| **`0x80`** | **Query State**      | Requests the current state prior to reading (`GET_REPORT`)                                                                                                             |

#### Device → Host (`GET_REPORT`)

|   Value    | Control Mode     | Description                                                                                                                                                                            |
| :--------: | :--------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **`0x80`** | **Host Control** | Software control is active; the device accepts updates to all parameters via both `CMD = 0x00` and `CMD = 0x01`                                                                        |
| **`0x88`** | **Manual Mode**  | Manual mode (the user adjusted settings via physical buttons or the rotary encoder on the pad). `FAN` changes sent with `CMD = 0x00` are blocked until `CMD = 0x01` is explicitly sent |

> [!IMPORTANT]
> **Hardware fan control arbitration:** In manual mode (`0x88`), the firmware protects user-selected fan speeds from being overwritten by background `CMD = 0x00` packets while still allowing lighting adjustments. To regain software control over fan speed (and switch the status flag back to `0x80`), the host must send a packet with **`CMD = 0x01`**.

---

### Byte 1: `FAN`

Fan rotation speed.

> [!IMPORTANT]
> The value is transmitted as a **percentage of maximum speed (`0–100%`, `0x00–0x64`)**, not in raw revolutions per minute (RPM).
>
> Sending `0x00` (`0%`) **does not stop the fan completely**—the controller maintains a hardware minimum baseline speed (**`300 RPM`**). To stop the fan completely, power off the device via [`Byte 2: PWR`](#byte-2-pwr) (`0x01`).

> [!WARNING]
> **No upper-bound clamping in firmware:** The controller firmware **does not clamp** incoming values to `0x64` (`100%`) and plugs any byte `0x01..0xFF` directly into its linear RPM calculation formula (for example, sending `0x96` (`150`) sets a target of **`4050 RPM`**). Host software must strictly clamp this value to `0x00..0x64` to avoid driving the fan beyond its rated maximum (`2800 RPM`).

#### Parameters and RPM Formula

The controller converts the speed percentage into target RPM using a linear formula (verified against the built-in display):

```text
RPM = 300                      // when FAN = 0x00 or 0x01
RPM = 300 + 25 * FAN           // when FAN >= 0x02
```

| Parameter                    | Value (HEX)  |  Decimal   |  Speed (`RPM`)   | Description                                                 |
| :--------------------------- | :----------: | :--------: | :--------------: | :---------------------------------------------------------- |
| **Minimum speed**            | `0x00..0x01` |  `0..1%`   |    `300 RPM`     | Hardware minimum while powered on (`PWR = 0x00`)            |
| **Medium speed**             |    `0x32`    |   `50%`    |    `1550 RPM`    | `300 + 25 × 50`                                             |
| **Maximum speed**            |    `0x64`    |   `100%`   |    `2800 RPM`    | Rated maximum (`300 + 25 × 100`)                            |
| **Out of range (Overdrive)** | `0x65..0xFF` | `101..255` | `2825..6675 RPM` | Unrated operation; not clamped by firmware                  |
| **Curve presets**            |  See table   |     —      |        —         | Automated profiles in [RPM Mode Presets](#rpm-mode-presets) |

---

### Byte 2: `PWR`

Device power state.

> [!NOTE]
> Uses **inverted logic**: `0x00` corresponds to powered on, and `0x01` corresponds to powered off.
>
> When set to `Off` (`0x01`), the fan stops completely and both the display and RGB lighting turn off; however, **all other parameters (`FAN`, `RGBSTAT`, `COLOR_PRESET`, `ANIM_SPEED`, `BRIGHTNESS`) are retained in controller registers** and automatically restored when powered back on (`0x00`).

|   Value    | State   | Description                                                           |
| :--------: | :------ | :-------------------------------------------------------------------- |
| **`0x00`** | **On**  | Device powered on (fan, display, and lighting active)                 |
| **`0x01`** | **Off** | Device powered off (fan completely stopped, display and lighting off) |

---

### Byte 3: `RGBSTAT`

Controls RGB lighting power state and animation mode. The most significant bit (`7`) disables lighting, while the lowest two bits (`1..0`) select the lighting effect.

```text
  7     6     5     4     3     2     1     0
+-----+-----------------------------+-----------+
| OFF |           Unknown           |   MODE    |
+-----+-----------------------------+-----------+
 0x80              0x00                 0x03
```

#### Bit Layout

|    Bits    | Field    |  Mask  | Value  | Description                            |
| :--------: | :------- | :----: | :----: | :------------------------------------- |
|  **`7`**   | **OFF**  | `0x80` |  `0`   | Lighting enabled                       |
|            |          |        |  `1`   | Lighting disabled (`0x80 \| mode`)     |
| **`6..2`** | **—**    | `0x00` |  `0`   | Unknown / reserved                     |
| **`1..0`** | **MODE** | `0x03` | `0x00` | **Solid** — static single color        |
|            |          |        | `0x01` | **Breathing** — smooth fade in/out     |
|            |          |        | `0x02` | **Gradient** — smooth color transition |
|            |          |        | `0x03` | **Chase** — running light effect       |

#### Combined Value Examples

| Byte Value |   Binary    | State    | Selected Mode                      |
| :--------: | :---------: | :------- | :--------------------------------- |
| **`0x00`** | `0000 0000` | Enabled  | Solid (`0x00`)                     |
| **`0x02`** | `0000 0010` | Enabled  | Gradient (`0x02`)                  |
| **`0x80`** | `1000 0000` | Disabled | Solid (`0x00`, retained in memory) |
| **`0x83`** | `1000 0011` | Disabled | Chase (`0x03`, retained in memory) |

---

### Byte 4: `COLOR_PRESET`

Selects a predefined lighting color. The hardware does not support arbitrary per-channel RGB values—only 5 fixed hardware presets are available.

|      Value       | Name       | Description                                               |
| :--------------: | :--------- | :-------------------------------------------------------- |
|    **`0x00`**    | **Red**    | Red                                                       |
|    **`0x01`**    | **Blue**   | Blue                                                      |
|    **`0x02`**    | **Green**  | Green                                                     |
|    **`0x03`**    | **Lilac**  | Lilac / purple                                            |
|    **`0x04`**    | **Orange** | Orange                                                    |
| **`0x05..0xFF`** | **—**      | Unsupported (clamped/reset by firmware to `0x00` / `Red`) |

> [!NOTE]
> This byte only takes effect in `Solid` (`0x00`) and `Breathing` (`0x01`) modes. In multi-color modes (`Gradient`, `Chase`), the preset selection is ignored by the controller.

---

### Byte 5: `ANIM_SPEED`

Lighting animation speed.

> [!NOTE]
> The protocol uses an **inverted scale**: `0x00` is the fastest animation speed, and `0x03` is the slowest rated speed. To convert a user-facing `0..3` scale (where `0` = slow, `3` = fast), use `0x03 - speed` (or `speed ^ 0x03`).

> [!WARNING]
> **No upper-bound clamping in firmware:** The controller does not clamp this value to `0x03` and accepts any byte `0x00..0xFF` into its register, causing **undefined behavior** (animation freezes into a static color at `0x04..0xFE`; LEDs turn off with erratic recovery on subsequent commands at `0xFF`). Host software must clamp this value to `0x00..0x03`.

|      Value       | Speed       | Description                               |
| :--------------: | :---------- | :---------------------------------------- |
|    **`0x00`**    | **Fastest** | Maximum animation speed                   |
|    **`0x01`**    | **Fast**    | High speed                                |
|    **`0x02`**    | **Slow**    | Low speed                                 |
|    **`0x03`**    | **Slowest** | Minimum rated animation speed             |
| **`0x04..0xFF`** | **—**       | Unsupported (undefined lighting behavior) |

---

### Byte 6: `BRIGHTNESS`

Lighting brightness level. Uses the full range of an unsigned 8-bit integer (256 levels: `0` to `255`).

|   Value (HEX)    | Decimal  | Description                    |
| :--------------: | :------: | :----------------------------- |
|    **`0x00`**    |   `0`    | Minimum brightness (0%)        |
| **`0x01..0xFE`** | `1..254` | Intermediate brightness levels |
|    **`0xFF`**    |  `255`   | Maximum brightness (100%)      |

> [!NOTE]
> The hardware accepts the full `0x00..0xFF` (`0–255`) range, though the official vendor software restricts its UI slider to a minimum of `0x14` (`20`).

---

### Byte 7: `CSUM`

Packet checksum, calculated as the **bitwise complement (NOT)** of the least significant byte of the sum of the first seven payload bytes (`Byte 0..6`, excluding `Report ID = 0x00`).

#### Calculation Parameters

| Parameter            | Value                                   | Description                                          |
| :------------------- | :-------------------------------------- | :--------------------------------------------------- |
| **Checksum Scope**   | `payload[0..7]`                         | First 7 payload bytes (`Report ID` excluded)         |
| **Formula**          | `!sum(payload[0..7])`                   | Bitwise negation of the low byte of the sum (`NOT`)  |
| **Equivalent Form**  | `0xFF.wrapping_sub(sum(payload[0..7]))` | Subtraction of the sum from `0xFF` modulo `256`      |
| **Validation Check** | `sum(packet[0..8]) == 0xFF`             | Sum of all 8 packet bytes modulo `256` equals `0xFF` |

> [!IMPORTANT]
> **Behavior on invalid checksum:** At the USB transport layer, the controller acknowledges the packet (`ACK` with no `STALL` error), but the firmware **silently discards** incoming `SET_REPORT` packets with an invalid `CSUM` (`sum(packet[0..8]) != 0xFF`), leaving the device state unchanged (verified experimentally).

#### Rust Reference Implementation

```rust
/// Calculates the checksum for the 7 payload bytes (Byte 0..=6).
pub fn calc_checksum(payload: &[u8; 7]) -> u8 {
    let sum = payload.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    !sum
}

/// Verifies the validity of a complete 8-byte packet (Byte 0..=7).
pub fn verify_checksum(packet: &[u8; 8]) -> bool {
    let sum = packet.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    sum == 0xFF
}

#[test]
fn test_checksum() {
    // Captured packet: 00 (Report ID) | 01 27 00 03 04 03 14 (Payload) | B9 (CSUM)
    let payload = [0x01, 0x27, 0x00, 0x03, 0x04, 0x03, 0x14];
    assert_eq!(calc_checksum(&payload), 0xB9);

    let full_packet = [0x01, 0x27, 0x00, 0x03, 0x04, 0x03, 0x14, 0xB9];
    assert!(verify_checksum(&full_packet));
}
```

#### Captured Packet Walkthrough

Transmitted `hidapi` buffer (9 bytes including `Report ID`): `[0x00, 0x01, 0x27, 0x00, 0x03, 0x04, 0x03, 0x14, 0xB9]`

```text
report_id = 0x00 // excluded from calculation
payload   = [0x01, 0x27, 0x00, 0x03, 0x04, 0x03, 0x14]
sum       = 0x01 + 0x27 + 0x00 + 0x03 + 0x04 + 0x03 + 0x14 = 0x46
csum      = !0x46 = 0xB9 // ✓
```

> **Packet breakdown:** set host control flag (`0x01`), fan at 39% (`0x27`), power on (`0x00`), lighting on in `Chase` mode (`0x03`), `Orange` preset (`0x04`), slowest animation speed (`0x03`), ~8% brightness (`0x14`), checksum `0xB9`.

---

### State Polling

The proprietary software polls the device at **1-second intervals (1 Hz)** to keep its state snapshot up to date and detect manual user input (the device transitioning to status `0x88`).

> [!NOTE]
> **Direct reading via `GET_REPORT`:** The controller always returns its current register state on a standard `GET_REPORT` call **without requiring a preceding `0x80` packet**. Sending `00 80 00 00 00 00 00 00 7F` beforehand mirrors the official software's polling loop, but is optional at the protocol level.

#### State Query Packet (Optional)

| Byte      | `0` (`CMD`) |  `1`   |  `2`   |  `3`   |  `4`   |  `5`   |  `6`   | `7` (`CSUM`) |
| :-------- | :---------: | :----: | :----: | :----: | :----: | :----: | :----: | :----------: |
| **Value** | **`0x80`**  | `0x00` | `0x00` | `0x00` | `0x00` | `0x00` | `0x00` |  **`0x7F`**  |

- **Payload (8 bytes):** `80 00 00 00 00 00 00 7F`
- **`hidapi` buffer (9 bytes with Report ID):** `00 80 00 00 00 00 00 00 7F`
- **Checksum:** `!0x80 = 0x7F`

---

### Captured Packet Examples

Real 9-byte `hidapi` buffers (`[Report ID, Byte 0..7]`) for parser and checksum verification:

| Operation | Packet (HEX)                 | Description                                                                                                              |
| :-------: | :--------------------------- | :----------------------------------------------------------------------------------------------------------------------- |
|   `SET`   | `00 01 13 00 03 04 03 14 CD` | Host mode (`0x01`), fan `19%`, on, `Chase` (`0x03`), `Orange` (`0x04`), speed `Slowest` (`0x03`), brightness `20`        |
|   `GET`   | `00 80 13 00 03 04 03 14 4E` | Device response: host control (`0x80`), fan `19%`, lighting active                                                       |
|   `SET`   | `00 00 2C 00 80 04 03 54 F8` | Update (`0x00`), fan `44%`, lighting **disabled** (`0x80`), `Orange` (`0x04`), speed `Slowest` (`0x03`), brightness `84` |
|   `GET`   | `00 88 01 00 82 04 03 14 D9` | Response in **manual mode** (`0x88`): fan `1%`, lighting disabled with `Gradient` mode retained (`0x82`)                 |
|   `SET`   | `00 80 00 00 00 00 00 00 7F` | State query packet (`Query State`)                                                                                       |

---

## RPM Mode Presets

> [!NOTE]
> The parameters and logic of the AI fan speed (RPM) presets were derived from analyzing the source code and behavior of the official software. In this driver, AI fan curves are implemented in software on the host side.

The tables below define the temperature-to-speed curves for each preset: target fan speed (`Speed`) and transmitted control byte (`Byte 1: FAN`) across temperature thresholds (`Temp`).

### Low Mode

| Temp (°C)      |  `0`   |  `10`  |  `20`  |  `30`  |  `40`  |  `50`  |  `60`  |  `70`  |  `80`  |  `90`  | `100`  |
| :------------- | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: |
| **Speed (%)**  |  `10`  |  `10`  |  `10`  |  `10`  |  `14`  |  `18`  |  `21`  |  `25`  |  `28`  |  `32`  |  `36`  |
| **Byte (hex)** | `0x0A` | `0x0A` | `0x0A` | `0x0A` | `0x0E` | `0x12` | `0x15` | `0x19` | `0x1C` | `0x20` | `0x24` |

### Medium Mode

| Temp (°C)      |  `0`   |  `10`  |  `20`  |  `30`  |  `40`  |  `50`  |  `60`  |  `70`  |  `80`  |  `90`  | `100`  |
| :------------- | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: |
| **Speed (%)**  |  `21`  |  `21`  |  `21`  |  `21`  |  `28`  |  `36`  |  `43`  |  `50`  |  `57`  |  `64`  |  `71`  |
| **Byte (hex)** | `0x15` | `0x15` | `0x15` | `0x15` | `0x1C` | `0x24` | `0x2B` | `0x32` | `0x39` | `0x40` | `0x47` |

### High Mode

| Temp (°C)      |  `0`   |  `10`  |  `20`  |  `30`  |  `40`  |  `50`  |  `60`  |  `70`  |  `80`  |  `90`  | `100`  |
| :------------- | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: |
| **Speed (%)**  |  `36`  |  `36`  |  `36`  |  `36`  |  `43`  |  `50`  |  `57`  |  `68`  |  `79`  |  `89`  | `100`  |
| **Byte (hex)** | `0x24` | `0x24` | `0x24` | `0x24` | `0x2B` | `0x32` | `0x39` | `0x44` | `0x4F` | `0x59` | `0x64` |

### Default Custom

| Temp (°C)      |  `0`   |  `10`  |  `20`  |  `30`  |  `40`  |  `50`  |  `60`  |  `70`  |  `80`  |  `90`  | `100`  |
| :------------- | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: | :----: |
| **Speed (%)**  |  `10`  |  `10`  |  `10`  |  `20`  |  `30`  |  `40`  |  `50`  |  `60`  |  `70`  |  `80`  |  `90`  |
| **Byte (hex)** | `0x0A` | `0x0A` | `0x0A` | `0x14` | `0x1E` | `0x28` | `0x32` | `0x3C` | `0x46` | `0x50` | `0x5A` |

---

## Acknowledgments

This specification builds upon community research and is shared in the same spirit of open knowledge.

- **[tal0nmallorca](https://github.com/tal0nmallorca/)** — author of the open-source Linux port [`llano-control`](https://github.com/tal0nmallorca/llano-control/) (see [`docs/PROTOCOL.md`](https://github.com/tal0nmallorca/llano-control/blob/main/docs/PROTOCOL.md)). That project provided the initial 8-byte packet layout and checksum formula, verified against USB traffic captures (PCAPNG).
- **The reverse-engineering community** — for established methodologies in analyzing USB HID protocols.
- **llano** and the developers of **GamePP (`GPP_USB_Center.exe`)** — for the hardware and software whose analysis helped confirm and expand these protocol details.

If you use or extend this protocol specification in your own projects, please credit the original Linux port above and retain this section.

---

## Disclaimer and License

This document describes an unofficial, reverse-engineered protocol provided strictly for interoperability and research purposes. This project is not affiliated with or endorsed by **llano** or **GamePP**. All trademarks belong to their respective owners.

> [!WARNING]
> Sending malformed or unexpected HID reports may leave the cooling pad controller in an unintended state. Always test on hardware you own and are prepared to power-cycle by disconnecting it from USB.

### License

The protocol specification and reference code in this document are licensed under the **MIT** License (see the [`LICENSE`](../LICENSE) file in the repository root for details).
