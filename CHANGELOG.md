# Changelog

## 0.6.0

- The app and tray menu now follow your system language on first launch. Russian and Chinese locales select Russian and Simplified Chinese. All other locales use English.
- Choose **System → Interface language → System default** to return to automatic selection. If you picked a language in 0.5.0, the app keeps it.
- CLI output, daemon logs, hardware diagnostics and installation scripts now use English. If you parse the output of `openrevo status` or `openrevo probe`, update your scripts to match the new labels.
- The [English README](https://github.com/AbyssMoon/open-revo-linux/blob/v0.6.0/README.md) is now the main guide. [Русский](https://github.com/AbyssMoon/open-revo-linux/blob/v0.6.0/README.ru.md) · [简体中文](https://github.com/AbyssMoon/open-revo-linux/blob/v0.6.0/README.zh.md)

## 0.5.0

- В разделе «Система» теперь можно выбрать русский, английский или упрощённый китайский. Окно и меню в трее переключаются сразу, приложение запоминает выбор.
- Переведены предупреждения и сообщения об ошибках в окне. CLI и журнал демона остаются на русском.
- При обновлении установите GUI, CLI и демон из одного выпуска. Изменился формат передачи ошибок. Если приложение открыто в трее, выйдите из него и запустите заново.
- Спасибо [@xingyuan06](https://github.com/xingyuan06) за переводы, переключатель языка и китайскую документацию в [PR #5](https://github.com/AbyssMoon/open-revo-linux/pull/5)!

[English](https://github.com/AbyssMoon/open-revo-linux/blob/v0.5.0/README.en.md) — Choose your interface language under **System → Interface language**.

[简体中文](https://github.com/AbyssMoon/open-revo-linux/blob/v0.5.0/README.zh.md) — 在「系统 → 界面语言」中切换语言，立即生效。

## 0.4.3

- На [MECHREVO WUJIE 15X PRO](https://github.com/AbyssMoon/open-revo-linux/blob/v0.4.3/README.md#15x-pro) (`WUJIE Series-X5SP4NAG`) «Офис», «Баланс» и «Турбо» теперь доступны с любыми версиями BIOS и EC. Обычная WUJIE 15X (`WUJIE15-GX5HRXG`) уже поддерживалась без привязки к прошивке.
- Для 15X PRO добавлены [замеры мощности CPU](https://github.com/AbyssMoon/open-revo-linux/blob/v0.4.3/docs/HARDWARE.md#15x-pro) на BIOS `N.1.10MRO07` с EC 1.3. Под длительной нагрузкой от сети получили 25, 45 и 65 Вт, от батареи — 25, 35 и 54 Вт. В окне показаны замеры для текущего источника питания, в `openrevo status` — оба варианта. На других прошивках мощность может отличаться.
- После обновления перезагрузитесь для загрузки драйвера 4.25.0.7. На обеих моделях `openrevo status` должен показать «3 режима».

## 0.4.2

- [MECHREVO KUANGSHI Series](https://github.com/AbyssMoon/open-revo-linux/blob/v0.4.2/README.md#kuangshi) (X6xx57TW, BIOS N.1.15MRO07) — «Офис», «Баланс» и «Турбо» доступны по умолчанию. После обновления перезагрузитесь для загрузки драйвера 4.25.0.5.
- На KUANGSHI для зарядки доступны штатные профили `high_capacity`, `balanced` и `stationary`. Порог определяет прошивка.
- Исправлено переключение на «Полный заряд» при попытке задать неподдерживаемый процентный лимит. Теперь `openrevo limit` на таких платах возвращает ошибку и сохраняет выбранный профиль.
- [English README](https://github.com/AbyssMoon/open-revo-linux/blob/v0.4.2/README.en.md) with installation instructions, model support and CLI examples.

## 0.4.1

- [MECHREVO WUJIE 15X PRO](https://github.com/AbyssMoon/open-revo-linux/blob/v0.4.1/README.md#15x-pro) (X5SP4NAG, BIOS N.1.20MRO17) поддерживается по умолчанию. Доступны «Офис», «Баланс» и «Турбо».
- Владелец подтвердил переключение между «Офисом» и «Балансом», RGB и телеметрию. «Турбо», нагрузку и сон пока не проверяли. Лимит заряда в процентах отключён.
- После обновления перезагрузитесь для загрузки драйвера 4.25.0.4. Если включали эксперимент в 0.4.0, перед перезагрузкой удалите добавленную строку `options tuxedo_io experimental_x5sp4nag=1` из конфигурации modprobe.

## 0.4.0

- MECHREVO WUJIE 15X PRO (X5SP4NAG, BIOS N.1.20MRO17) — [экспериментальные режимы](https://github.com/AbyssMoon/open-revo-linux/blob/v0.4.0/README.md#15x-pro) по запросу. RGB работает без эксперимента. Процентный лимит заряда для PRO отключён.
- Драйвер 4.25.0.3 прекращает переключение режима при ошибке чтения EC и возвращает ошибку приложению.
- DKMS, переносная сборка и скрипт разработчика выбирают версионный GCC по конфигурации ядра. При сбое DKMS показывает диагностику. Установщик собирает новые модули до удаления старых.
- Единый RPM для Fedora x86_64. Сборка RPM на Fedora 45, проверки драйвера на Fedora 44, 45 и Ubuntu.

## 0.3.0

- Вкладка «Батарея»: число циклов и напряжение, до которого EC заряжает батарею
  («EC заряжает до 16,8 В из 17,8 В»). Прошивка снижает напряжение заряда на «износ», а из-за
  её ошибки на WUJIE 15X снимает максимальные 250 мВ на банку — поэтому «здоровье» батареи
  занижено. Подробно — [docs/RESEARCH.md](docs/RESEARCH.md#напряжение-заряда-и-износ-батареи).
- То же в `openrevo status` и `openrevo probe`.
- Демон читает окно памяти EC (`0xFED50000`, только чтение) — только на MECHREVO.

## 0.2.0

- Профили заряда теперь останавливают зарядку на проценте: «Полный заряд» — 100%,
  «Баланс» — 80%, «Всегда от сети» — 60%. Свой лимит 40–100% — `openrevo limit`.
  Прошивка MECHREVO с завода лимит не соблюдает; демон обходит это так, как разобрано
  на WUJIE 14XA ([gist w568w](https://gist.github.com/w568w/957976b59906e0ce5d6c13ad342e1593)).
  Проверено на WUJIE 15X. Сохранённый профиль `balanced` / `stationary` при обновлении
  становится лимитом 80 / 60%.
- «Вентиляторы на максимум» — на вкладке «Производительность», в меню трея и
  `openrevo fanmax on|off|toggle`. После перезагрузки снова автоматика.
- Подсветка клавиатуры: включение, яркость 1–4 и цвет (вкладка «Клавиатура», меню трея,
  `openrevo kbd`). Драйвер при загрузке гасит подсветку — демон возвращает яркость и цвет,
  в том числе выставленные клавишей Fn.
- «Питание» на вкладке «Система»: USB при выключенном ноутбуке (`openrevo usbcharge`) и
  включение при подключении зарядки (`openrevo acboot`).
- Полоски оборотов вентиляторов больше не растут от нуля на каждом обновлении.
- Пакет: при обновлении демон останавливается на время перезагрузки модулей драйвера —
  раньше оставался загруженным старый `tuxedo_io`.
- Драйвер: патч `0003-mechrevo-charge-limit.patch` (новые ioctl в `tuxedo_io`), версия 4.25.0.2.

## 0.1.0

- Первый выпуск для MECHREVO WUJIE 15X: режимы «Офис», «Баланс», «Турбо» (25 / 45 / 65 Вт
  от сети), профиль заряда батареи, Fn Lock, мониторинг CPU, вентиляторов и батареи,
  значок в трее, команда `openrevo`.
- Драйвер — tuxedo-drivers 4.25.0 с патчами для MECHREVO, ставится через DKMS.
- Пакеты для Fedora 44+ и Ubuntu 24.04+ / Debian 13+, переносная сборка.
