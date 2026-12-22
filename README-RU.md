# BatteryHub — коротко по-русски

<p align="center">
  <img src="res/batteryhub-logo.png" width="80" alt="BatteryHub">
</p>

<p align="center">
  <b>Заряд мыши, клавиатуры, наушников и геймпада — на панели задач Windows 10/11.</b><br>
  <sub>Один exe на Rust. Без службы, драйверов и фирменного софта.</sub>
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/champion3k/batteryhub-rust?label=release&color=2EA44F"></a>
  <img alt="Downloads" src="https://img.shields.io/github/downloads/champion3k/batteryhub-rust/total?label=downloads&color=2EA44F">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white">
  <img alt="GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-blue">
</p>

<p align="center">
  <img src="docs/hero-taskbar-1911.svg" width="100%" alt="BatteryHub на панели задач: клавиатура 82%, наушники 64% на зарядке, мышь 12% ниже порога">
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Download" src="https://img.shields.io/badge/Download-BatteryHub--Setup-2EA44F?style=for-the-badge&logo=windows&logoColor=white"></a>
</p>

Полное описание, скриншоты и список изменений — в [README.md](README.md).

## Что показывает

- **Проценты рядом с часами** — иконка устройства и заряд, без наведения мышью.
- **Три вида индикатора** — проценты, батарея, батарея + проценты. Иконка устройства остаётся рядом.
- **Скрытие и порядок** — устройство можно убрать с панели задач или двигать выше/ниже; всё сохраняется.
- **Цвет состояния** — красный ниже вашего порога, янтарный до 50%, пульсирующая зелёная молния при зарядке, синяя при 100%, серый во сне.
- **Пульсация по желанию** — включается и выключается в меню.
- **Свой порог** для каждого устройства: 5 / 10 / 15 / 20 / 30 / 40 / 50%.
- **История заряда** — 24 часа / 7 / 30 дней, скорость разряда и время до нуля.
- **Экспорт истории в CSV** — выберите устройство и период, затем нажмите «Скачать CSV»; время в UTC.
- **Месяц как на ладони** — heatmap 24 часа × 30 дней: видно, в какие часы садится.
- **Метки событий** — «на зарядке» и «снято» прямо на графике.
- **Язык истории** — страница открывается на языке виджета; переключатель в шапке меняет её до следующего открытия.
- **Плавная смена периода** — 24 ч / 7 / 30 дней без рывка.
- **Сворачиваемые блоки** — «Уровень заряда» и «Месяц как на ладони» можно свернуть; выбор запоминается.
- **Живой прогноз** — «~6 ч» до нуля, при зарядке — время до полного.
- **Нативные тосты** — низкий заряд, начало зарядки и 100% в центре уведомлений Windows; есть откат на старый balloon.
- **Свои иконки** — PNG/ICO вручную, поиск по названию с вырезанием фона, размер 12–32 px; без своей картинки рисуется встроенная белая иконка устройства, батарея остаётся цветной.
- **Набор иконок** — старые глифы 1.8.0 или новые контурные иконки, переключение в меню.
- **Трей-режим** — если панель задач вертикальная или нестандартная.
- **Переименование устройства** — своё имя для панели задач, меню, уведомлений и истории; устройство имя не меняет.
- **Оставлять при отключении** — устройство остаётся на панели задач приглушённым с последним зарядом, даже если приёмник вынули или гарнитуру выключили.
- **Пауза в полноэкранных играх** — чтение заряда откладывается, пока открыто полноэкранное приложение, и возобновляется после выхода.
- **Уведомление о 100%** — отдельный переключатель; низкий заряд и начало зарядки приходят как раньше.
- **Десять языков** — русский, английский, украинский, немецкий, испанский, французский, польский, португальский, китайский, японский; автозапуск и проверка обновлений.

## Индикатор заряда

<p align="center">
  <img src="docs/modes.svg" width="100%" alt="Три режима: проценты, иконка батареи, батарея и проценты">
</p>

<p align="center">
  <img src="docs/languages.svg" width="100%" alt="Десять языков интерфейса">
</p>

<p align="center">
  <img src="docs/toast.png" width="520" alt="Нативный тост Windows">
</p>

## Состояния

<p align="center">
  <img src="docs/states.svg" width="100%" alt="Состояния BatteryHub: обычный заряд, янтарный, низкий, зарядка, заряжено, сон, кабель, нет данных">
</p>

<p align="center">
  <img src="docs/pulse.gif" width="720" alt="Молния пульсирует при зарядке">
  <br>
  <sub>Молния пульсирует, пока идёт зарядка. Анимация отключается вместе с эффектами Windows.</sub>
</p>

### Тёмная и светлая панель

| Тёмная | Светлая |
|:---:|:---:|
| <img src="docs/taskbar-dark.png" alt="BatteryHub на тёмной панели задач"> | <img src="docs/taskbar-light.png" alt="BatteryHub на светлой панели задач"> |

## Устройства

- **AJAZZ AJ159 APEX** и AJ-серия на SONiX — 2.4 ГГц, `3151:5007`.
- **Dark Project HS5 V2** — по Bluetooth. Донгл 2.4 ГГц заряд не передаёт.
- **Sony DualSense / DualShock 4** — USB или Bluetooth.
- **AULA F75 / F87 Pro / F99** — 2.4 ГГц, `3554:FA09`.
- **Attack Shark** — Xenta `1D57:FA60` / `FA61`, на кабеле `1D57:2155` показывается зарядка; плюс приёмники Rongyuan.
- **WOBKEY Rainy 75 Pro** — USB `320F:5055` или 2.4 ГГц `320F:5088`.
- **IO by Red Square Aurora** — приёмник `3554:FB08` или кабель `3554:FB09`.
- **VXE R1 SE+** — приёмник `373B:1085` или кабель `3554:F58F`; R1 Pro Max, VGN Dragonfly 4K и VXE Mouse 1K Dongle `3554:F58E` читаются тем же протоколом.
- **VXE V1 / Siren V1** — по Bluetooth, если Windows отдаёт уровень заряда. Донгл 2.4 ГГц передаёт только звук.
- **ASUS ROG Pelta** — донгл 2.4 ГГц `0B05:1B84` или кабель `0B05:1B82`; протокол A501, нужна проверка на живом устройстве.
- **AJAZZ AJ139 PRO / AJ179 (dual-mode)** — кабель `248A:5C2E` / `5D2E` / `5E2E`, приёмник `249A:5C2F`; протокол `0x10`.
- **Logitech G435 LIGHTSPEED** — `046D:0ADF` / `046D:0ACB`; **Logitech G PRO X 2 / G522 / ASTRO A20 X** — `046D:0AF7` / `0B18` / `0B35`; **Razer BlackShark V2 Pro** — `1532:0555` / `0A49`; **DAREU EM901X / Fantech Helios Go XD5** — `260D:1074` / `1090`, `25A7:FA7C` / `FA7B`.
- **Philips Evnia SPK9418** — `25AA:2012`; **MCHOSE V9 Pro / X9 / V9 Turbo** — `291D:385D`, `3837:6045`, `3837:600A`; **HECATE G5 Max** — `35BB:A00B` / `35BB:A211`; **IO Graphite 2 Pro Wireless** — `4C4A:4155`; **Cidoo QK61 V2, PMO / WOBKEY Wave 75, URX Core75** — донгл `36B0:3002`; **Havit H2039BG, VXE V1, ATK N9 V2** — `10D6:B011`, `10D6:0016`, `373B:1262 / 12D4 / 12D6`.
- **Keychron, HyperX, Corsair Void, Audeze Maxwell, Jabra, JBL Quantum 800, ASUS ROG, ZOWIE, VAXEE, Endgame Gear, Finalmouse, Ninjutso, Pulsar, Scyrox, WAIZOWL, Delux, Darmoshark, Sonix, Akko, NuPhy, iKBC, Rapoo, DAREU, CHERRY** — драйверы из upstream BatteryHub.
- **Более 100 моделей CompX** — `3554:*`, `373B:*`, `260D:*`, `391D:*` и др., включая Ardor Gaming Impact `3554:F5D5`; только read-only запрос `08 04`.
- Любые другие устройства, которые BatteryHub умеет читать.

Подробная таблица с состоянием проверки — в [README.md](README.md#поддерживаемые-устройства).

## Как это работает

<p align="center">
  <img src="docs/pipeline.svg" width="100%" alt="Схема: устройство, Windows HID или Bluetooth, драйвер модели, вывод">
</p>

Приложение читает те же HID-отчёты, что и фирменный софт, через Win32 HID API. Драйверы идут по цепочке и проверяют свой `VID:PID`, в конце — Generic HID/Bluetooth. Опрос идёт по расписанию (1–60 мин) и сразу при подключении или отключении.

## Запуск

Готовый установщик: [Releases](../../releases/latest) — `BatteryHub-Taskbar-Setup-v1.9.11.exe`.

Или из исходников:

```powershell
cargo build --release
.\target\release\batteryhub-taskbar.exe
```

Установка в `%LOCALAPPDATA%\Programs\BatteryHub\Taskbar` с автозапуском:

```powershell
.\release\BatteryHub-Taskbar-Setup-v1.9.11.exe /install /S /autostart=yes
```

## Язык

Правый клик по процентам → **Язык** → **English**, **Русский**, **Українська**, **Deutsch**, **Español**, **Français**, **Polski**, **Português**, **中文**, **日本語**. Выбор сохраняется в
`HKCU\Software\BatteryHub\Taskbar\Language`. При первом запуске язык берётся из языка Windows.

На странице **История заряда** язык переключается отдельным списком в шапке: он действует только
на страницу и запоминается в cookie, не меняя язык виджета.

## Лицензия

GPL-3.0-or-later. Основа — [BatteryHub (Rust)](https://github.com/ferloom/Wireless-Device-Battery-Monitor), переписанный с C++ BatteryHub by krisgfx9. Полный текст лицензии — в [LICENSE](LICENSE).
