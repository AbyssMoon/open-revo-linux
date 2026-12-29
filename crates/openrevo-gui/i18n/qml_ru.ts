<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE TS>
<TS version="2.1" language="ru" sourcelanguage="en">
  <context>
    <name></name>
    <message id="app.no_daemon">
      <source>no daemon connection</source>
      <translation>нет связи с демоном</translation>
    </message>
    <message id="warn.daemon_down">
      <source>Daemon not running: sudo systemctl start openrevod</source>
      <translation>Демон не запущен: sudo systemctl start openrevod</translation>
    </message>
    <message id="warn.unsupported_model">
      <source>This model is not on the list of supported MECHREVO laptops.</source>
      <translation>Модель вне списка поддерживаемых ноутбуков MECHREVO.</translation>
    </message>
    <message id="nav.perf">
      <source>Performance</source>
      <translation>Производительность</translation>
    </message>
    <message id="nav.battery">
      <source>Battery</source>
      <translation>Батарея</translation>
    </message>
    <message id="nav.keys">
      <source>Keyboard</source>
      <translation>Клавиатура</translation>
    </message>
    <message id="nav.system">
      <source>System</source>
      <translation>Система</translation>
    </message>
    <message id="nav.about">
      <source>About</source>
      <translation>О программе</translation>
    </message>
    <message id="tray.mode">
      <source>Mode: %1</source>
      <translation>Режим: %1</translation>
    </message>
    <message id="tray.no_daemon">
      <source>No connection to daemon</source>
      <translation>Нет связи с демоном</translation>
    </message>
    <message id="tray.battery">
      <source>Battery: %1%</source>
      <translation>Батарея: %1%</translation>
    </message>
    <message id="tray.charge_up_to">
      <source>charging up to %1%</source>
      <translation>заряд до %1%</translation>
    </message>
    <message id="tray.kbd">
      <source>Keyboard backlight</source>
      <translation>Подсветка клавиатуры</translation>
    </message>
    <message id="tray.hide">
      <source>Hide window</source>
      <translation>Скрыть окно</translation>
    </message>
    <message id="tray.show">
      <source>Show window</source>
      <translation>Открыть окно</translation>
    </message>
    <message id="tray.quit">
      <source>Quit</source>
      <translation>Выход</translation>
    </message>
    <message id="fanmax.title">
      <source>Fans at maximum</source>
      <translation>Вентиляторы на максимум</translation>
    </message>
    <message id="mode.office">
      <source>Office</source>
      <translation>Офис</translation>
    </message>
    <message id="mode.balanced">
      <source>Balanced</source>
      <translation>Баланс</translation>
    </message>
    <message id="mode.turbo">
      <source>Turbo</source>
      <translation>Турбо</translation>
    </message>
    <message id="mode.hint.office">
      <source>Quieter and cooler, lasts longer on battery</source>
      <translation>Тише и холоднее, дольше от батареи</translation>
    </message>
    <message id="mode.hint.balanced">
      <source>Everyday use</source>
      <translation>Обычная работа</translation>
    </message>
    <message id="mode.hint.turbo">
      <source>Maximum power, louder fans</source>
      <translation>Максимум мощности, вентиляторы громче</translation>
    </message>
    <message id="mode.watts">
      <source>≈ %1 W</source>
      <translation>≈ %1 Вт</translation>
    </message>
    <message id="mode.limits_battery">
      <source>
CPU on battery: %1 W, short boost to %2 W</source>
      <translation>
CPU от батареи: %1 Вт, кратковременно до %2 Вт</translation>
    </message>
    <message id="mode.limits_ac">
      <source>
CPU on AC: %1 W, short boost to %2 W</source>
      <translation>
CPU от сети: %1 Вт, кратковременно до %2 Вт</translation>
    </message>
    <message id="perf.unknown_mode">
      <source>EC reports an unnamed mode: 0x%1</source>
      <translation>EC сообщает режим без названия: 0x%1</translation>
    </message>
    <message id="perf.cpu_power">
      <source>CPU power</source>
      <translation>потребление CPU</translation>
    </message>
    <message id="perf.frequency">
      <source>frequency</source>
      <translation>частота</translation>
    </message>
    <message id="perf.temperature">
      <source>temperature</source>
      <translation>температура</translation>
    </message>
    <message id="perf.fan">
      <source>fan %1</source>
      <translation>вентилятор %1</translation>
    </message>
    <message id="perf.fan_second">
      <source>2</source>
      <translation>второй</translation>
    </message>
    <message id="perf.fan_stopped">
      <source>stopped</source>
      <translation>стоит</translation>
    </message>
    <message id="fanmax.on">
      <source>Both fans run at full speed: louder, but the laptop stays cooler. Automatic control returns after a reboot.</source>
      <translation>Оба вентилятора на полных оборотах — громко, но ноутбук холоднее. После перезагрузки снова включится автоматика.</translation>
    </message>
    <message id="fanmax.off">
      <source>For long heavy loads such as gaming, compiling or rendering. Automatic control usually copes on its own.</source>
      <translation>Для долгой тяжёлой нагрузки: игры, сборка, рендер. Обычно автоматика справляется сама.</translation>
    </message>
    <message id="perf.measured_battery">
      <source>Measurements for this board under full load on battery. </source>
      <translation>Замеры для этой платы при полной нагрузке от батареи. </translation>
    </message>
    <message id="perf.measured_ac">
      <source>Measurements for this board under full load on 100 W USB-C PD. </source>
      <translation>Замеры для этой платы при полной нагрузке от USB-C PD 100 Вт. </translation>
    </message>
    <message id="perf.measured_suffix">
      <source>Power depends on firmware and the power source.</source>
      <translation>Мощность зависит от прошивки и источника питания.</translation>
    </message>
    <message id="perf.cli_hint">
      <source>From the command line: openrevo perf office|balanced|turbo, openrevo fanmax on|off — you can bind these to a keyboard shortcut.</source>
      <translation>Командой: openrevo perf office|balanced|turbo, openrevo fanmax on|off — можно назначить на сочетание клавиш.</translation>
    </message>
    <message id="charge.high_capacity">
      <source>Full charge</source>
      <translation>Полный заряд</translation>
    </message>
    <message id="charge.balanced">
      <source>Balanced</source>
      <translation>Баланс</translation>
    </message>
    <message id="charge.stationary">
      <source>Stationary</source>
      <translation>Всегда от сети</translation>
    </message>
    <message id="charge.hint.high_capacity">
      <source>Maximum runtime away from the socket — for example, before a trip</source>
      <translation>Максимум времени работы без розетки — например, в дорогу</translation>
    </message>
    <message id="charge.hint.balanced">
      <source>Enough for a normal day, and the battery wears more slowly</source>
      <translation>Хватит на обычный день, а батарея изнашивается медленнее</translation>
    </message>
    <message id="charge.hint.stationary">
      <source>The laptop is almost always plugged in, so the battery will last the longest</source>
      <translation>Ноутбук почти всегда подключён к сети — батарея прослужит дольше всего</translation>
    </message>
    <message id="batt.state.charging">
      <source>⚡ Charging</source>
      <translation>⚡ Заряжается</translation>
    </message>
    <message id="batt.state.discharging">
      <source>Discharging</source>
      <translation>Разряжается</translation>
    </message>
    <message id="batt.state.not_charging">
      <source>⏸ Not charging</source>
      <translation>⏸ Не заряжается</translation>
    </message>
    <message id="batt.state.full">
      <source>Full</source>
      <translation>Заряжена</translation>
    </message>
    <message id="batt.held_at">
      <source>⏸ Charge held at %1%</source>
      <translation>⏸ Заряд держится на уровне %1%</translation>
    </message>
    <message id="batt.on_ac">
      <source>on AC</source>
      <translation>от сети</translation>
    </message>
    <message id="batt.on_battery">
      <source>on battery</source>
      <translation>от батареи</translation>
    </message>
    <message id="batt.remaining">
      <source>about %1 left</source>
      <translation>осталось ~%1</translation>
    </message>
    <message id="batt.until_full">
      <source>about %1 until full</source>
      <translation>до полной ~%1</translation>
    </message>
    <message id="batt.energy_of">
      <source>%1 of %2 Wh</source>
      <translation>%1 из %2 Вт·ч</translation>
    </message>
    <message id="batt.design_capacity">
      <source>full capacity %1% of design (%2 Wh)</source>
      <translation>полная ёмкость %1% от паспортной (%2 Вт·ч)</translation>
    </message>
    <message id="batt.ec_charges_to">
      <source>EC charges to %1 of %2</source>
      <translation>EC заряжает до %1 из %2</translation>
    </message>
    <message id="batt.cycles">
      <source>cycles: %1</source>
      <translation>циклов: %1</translation>
    </message>
    <message id="batt.voltage_tip">
      <source>The battery is rated to charge up to %1. The laptop firmware lowers this voltage to preserve the battery as it ages, so less energy enters the battery.</source>
      <translation>Батарея рассчитана на заряд до %1. Прошивка ноутбука снижает это напряжение, чтобы беречь батарею по мере износа, — и в батарею входит меньше энергии.</translation>
    </message>
    <message id="batt.derating">
      <source>The firmware undercharges the battery by %1, so full capacity is below the rated value even if the battery itself has less wear.</source>
      <translation>Прошивка недозаряжает батарею на %1 — поэтому полная ёмкость ниже паспортной, даже если сама батарея изношена меньше.</translation>
    </message>
    <message id="batt.profile_title">
      <source>Charging profile</source>
      <translation>Профиль заряда</translation>
    </message>
    <message id="batt.upto">
      <source>up to %1%</source>
      <translation>до %1%</translation>
    </message>
    <message id="batt.custom_limit">
      <source>A custom limit is active: charge up to %1% (set with openrevo limit). Choose a profile to return to the usual settings.</source>
      <translation>Сейчас задан свой лимит: заряд до %1% (командой openrevo limit). Выберите профиль, чтобы вернуться к обычным настройкам.</translation>
    </message>
    <message id="batt.limit_tip">
      <source>The battery ages faster if it is kept at 100% for long periods. If the laptop is mostly plugged in, choose Balanced or Stationary: charging stops at the selected level and the laptop keeps running from AC. Before a trip, choose Full charge.

If the charge is already above the selected level, it is not discharged — the battery simply stops charging until it drops below. The setting is stored in the laptop itself and works even when the app is closed.</source>
      <translation>Батарея стареет быстрее, если подолгу держать её заряженной до 100%. Если ноутбук в основном работает от розетки, выберите «Баланс» или «Всегда от сети»: зарядка остановится на нужном уровне, а ноутбук продолжит работать от сети. Перед поездкой включите «Полный заряд».

Если заряд уже выше выбранного уровня, он не сбрасывается — батарея просто не заряжается, пока не разрядится ниже. Настройка хранится в самом ноутбуке и работает, даже когда программа закрыта.</translation>
    </message>
    <message id="batt.fw_note">
      <source>The laptop firmware determines the charge level for each profile. In gentler profiles, the indicator may show 100% with less energy stored. An exact percentage cannot be set on this model.</source>
      <translation>Уровень заряда для каждого профиля определяет прошивка ноутбука. В щадящих профилях индикатор может показывать 100% при меньшем запасе энергии. Задать точный процент на этой модели нельзя.</translation>
    </message>
    <message id="unit.w">
      <source>W</source>
      <translation>Вт</translation>
    </message>
    <message id="unit.ghz">
      <source>GHz</source>
      <translation>ГГц</translation>
    </message>
    <message id="unit.volt">
      <source>V</source>
      <translation>В</translation>
    </message>
    <message id="unit.wh">
      <source>Wh</source>
      <translation>Вт·ч</translation>
    </message>
    <message id="duration.hm">
      <source>%1 h %2 min</source>
      <translation>%1 ч %2 мин</translation>
    </message>
    <message id="duration.m">
      <source>%1 min</source>
      <translation>%1 мин</translation>
    </message>
    <message id="kbd.backlight">
      <source>Keyboard backlight</source>
      <translation>Подсветка клавиатуры</translation>
    </message>
    <message id="kbd.hint">
      <source>Brightness can also be changed with the Fn key on the laptop — the app remembers it and restores it after a reboot.</source>
      <translation>Яркость меняется и клавишей Fn на ноутбуке — программа её запомнит и вернёт после перезагрузки.</translation>
    </message>
    <message id="kbd.brightness">
      <source>Brightness</source>
      <translation>Яркость</translation>
    </message>
    <message id="kbd.color">
      <source>Color</source>
      <translation>Цвет</translation>
    </message>
    <message id="kbd.color.white">
      <source>White</source>
      <translation>Белый</translation>
    </message>
    <message id="kbd.color.red">
      <source>Red</source>
      <translation>Красный</translation>
    </message>
    <message id="kbd.color.orange">
      <source>Orange</source>
      <translation>Оранжевый</translation>
    </message>
    <message id="kbd.color.yellow">
      <source>Yellow</source>
      <translation>Жёлтый</translation>
    </message>
    <message id="kbd.color.green">
      <source>Green</source>
      <translation>Зелёный</translation>
    </message>
    <message id="kbd.color.cyan">
      <source>Cyan</source>
      <translation>Бирюзовый</translation>
    </message>
    <message id="kbd.color.blue">
      <source>Blue</source>
      <translation>Синий</translation>
    </message>
    <message id="kbd.color.purple">
      <source>Purple</source>
      <translation>Фиолетовый</translation>
    </message>
    <message id="kbd.fn_unsupported">
      <source>Fn Lock is not supported</source>
      <translation>Fn Lock не поддерживается</translation>
    </message>
    <message id="kbd.fn_on">
      <source>The top row works as F1–F12; media functions use Fn.</source>
      <translation>Верхний ряд работает как F1–F12, мультимедиа — с Fn.</translation>
    </message>
    <message id="kbd.fn_off">
      <source>The top row controls media and brightness; F1–F12 require Fn.</source>
      <translation>Верхний ряд — мультимедиа и яркость, F1–F12 — с Fn.</translation>
    </message>
    <message id="kbd.cli_hint">
      <source>From the command line: &lt;tt&gt;openrevo fnlock toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd color blue&lt;/tt&gt;.</source>
      <translation>Командой: &lt;tt&gt;openrevo fnlock toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd color blue&lt;/tt&gt;.</translation>
    </message>
    <message id="system.language">
      <source>Interface language</source>
      <translation>Язык интерфейса</translation>
    </message>
    <message id="system.language_hint">
      <source>Applies immediately and is remembered.</source>
      <translation>Применяется сразу и запоминается.</translation>
    </message>
    <message id="system.power">
      <source>Power</source>
      <translation>Питание</translation>
    </message>
    <message id="system.usb_title">
      <source>USB power while powered off</source>
      <translation>USB при выключенном ноутбуке</translation>
    </message>
    <message id="system.usb_hint">
      <source>USB ports stay powered while the laptop is off, so you can charge a phone. On battery, this drains the battery.</source>
      <translation>Порты USB дают питание, когда ноутбук выключен, — можно заряжать телефон. От батареи это расходует заряд.</translation>
    </message>
    <message id="system.boot_title">
      <source>Power on when the charger is connected</source>
      <translation>Включаться при подключении зарядки</translation>
    </message>
    <message id="system.boot_hint">
      <source>The laptop turns itself on as soon as a charger is connected.</source>
      <translation>Ноутбук сам включится, как только к нему подключат зарядку.</translation>
    </message>
    <message id="system.info">
      <source>System information</source>
      <translation>Сведения о системе</translation>
    </message>
    <message id="system.vendor">
      <source>Vendor</source>
      <translation>Производитель</translation>
    </message>
    <message id="system.model">
      <source>Model</source>
      <translation>Модель</translation>
    </message>
    <message id="system.board">
      <source>Board</source>
      <translation>Плата</translation>
    </message>
    <message id="system.bios">
      <source>BIOS</source>
      <translation>BIOS</translation>
    </message>
    <message id="system.ec">
      <source>EC</source>
      <translation>EC</translation>
    </message>
    <message id="system.serial">
      <source>Serial number</source>
      <translation>Серийный номер</translation>
    </message>
    <message id="system.colon">
      <source>: </source>
      <translation>: </translation>
    </message>
    <message id="system.backend">
      <source>Backend: %1</source>
      <translation>Бэкенд: %1</translation>
    </message>
    <message id="backend.mock">
      <source>mock (WUJIE 15X emulation)</source>
      <translation>mock (эмуляция WUJIE 15X)</translation>
    </message>
    <message id="backend.modes">
      <source>%1 modes</source>
      <translation>%1 режима</translation>
    </message>
    <message id="err.connection">
      <source>cannot reach the openrevod daemon (%1): %2</source>
      <translation>нет связи с демоном openrevod (%1): %2</translation>
    </message>
    <message id="err.bad_reply">
      <source>unexpected daemon response: %1: %2</source>
      <translation>непонятный ответ демона: %1: %2</translation>
    </message>
    <message id="err.bad_request">
      <source>invalid request: %1</source>
      <translation>неверный запрос: %1</translation>
    </message>
    <message id="err.driver_missing">
      <source>missing /dev/tuxedo_io (%1): the tuxedo_io module is not loaded or the driver is not built for this kernel</source>
      <translation>нет /dev/tuxedo_io (%1): модуль tuxedo_io не загружен или драйвер не собран под это ядро</translation>
    </message>
    <message id="err.not_uniwill">
      <source>tuxedo_io did not find the Uniwill interface: this is not a Uniwill-platform laptop</source>
      <translation>tuxedo_io не нашёл интерфейс Uniwill: это не ноутбук на платформе Uniwill</translation>
    </message>
    <message id="err.no_ec_mem">
      <source>the EC memory window is unavailable</source>
      <translation>окно памяти EC недоступно</translation>
    </message>
    <message id="err.ioctl_unsupported">
      <source>ioctl %1: the driver does not support this on this model (%2)</source>
      <translation>ioctl %1: драйвер не поддерживает это для этой модели (%2)</translation>
    </message>
    <message id="err.no_kbd_led">
      <source>no keyboard backlight in /sys/class/leds</source>
      <translation>нет подсветки клавиатуры в /sys/class/leds</translation>
    </message>
    <message id="err.no_path">
      <source>missing %1</source>
      <translation>нет %1</translation>
    </message>
    <message id="err.no_charge_profiles">
      <source>the driver does not support charging profiles for this model</source>
      <translation>драйвер не поддерживает профили заряда для этой модели</translation>
    </message>
    <message id="err.unknown_charge_profile">
      <source>unknown charging profile “%1”</source>
      <translation>неизвестный профиль заряда «%1»</translation>
    </message>
    <message id="err.single_color">
      <source>the backlight is single-color</source>
      <translation>подсветка одноцветная</translation>
    </message>
    <message id="err.no_battery_cycles">
      <source>EC did not report the cycle count</source>
      <translation>EC не отдал число циклов</translation>
    </message>
    <message id="err.bad_voltage">
      <source>EC reported an implausible charging voltage</source>
      <translation>EC отдал неправдоподобное напряжение заряда</translation>
    </message>
    <message id="err.profile_not_applied">
      <source>charging profile “%1” did not apply; it is set to “%2”</source>
      <translation>профиль заряда «%1» не включился: стоит «%2»</translation>
    </message>
    <message id="err.limit_range">
      <source>charge limit %1%: allowed range is %2 to %3</source>
      <translation>лимит заряда %1%: допустимо от %2 до %3</translation>
    </message>
    <message id="err.limit_not_written">
      <source>charge limit %1% was not written: EC reports %2%</source>
      <translation>лимит заряда %1% не записался: EC сообщает %2%</translation>
    </message>
    <message id="err.limit_not_enabled">
      <source>charge limit %1% was written, but EC did not enable it (0x0742 bit 2 = 0)</source>
      <translation>лимит заряда %1% записан, но EC его не включил (0x0742 бит 2 = 0)</translation>
    </message>
    <message id="err.mode_not_applied">
      <source>mode “%1” did not apply: EC reports 0x%2</source>
      <translation>режим «%1» не включился: EC сообщает 0x%2</translation>
    </message>
    <message id="err.fan_not_enabled">
      <source>fans at maximum: EC did not enable them</source>
      <translation>вентиляторы на максимум: EC не включил</translation>
    </message>
    <message id="err.fan_not_disabled">
      <source>fans at maximum: EC did not disable them</source>
      <translation>вентиляторы на максимум: EC не выключил</translation>
    </message>
    <message id="err.no_modes_board">
      <source>the driver did not enable modes for board “%1” — mode switching is unavailable</source>
      <translation>драйвер не включил режимы для платы «%1» — переключение режимов недоступно</translation>
    </message>
    <message id="err.no_modes">
      <source>the driver did not enable modes for this board (a patch containing its name is required, see docs/HARDWARE.md)</source>
      <translation>драйвер не включил режимы для этой платы (нужен патч с её именем, см. docs/HARDWARE.md)</translation>
    </message>
    <message id="err.prefix.perf">
      <source>mode: </source>
      <translation>режим: </translation>
    </message>
    <message id="err.prefix.charge_profile">
      <source>charging profile: </source>
      <translation>профиль заряда: </translation>
    </message>
    <message id="err.prefix.charge_limit">
      <source>charge limit: </source>
      <translation>лимит заряда: </translation>
    </message>
    <message id="about.text">
      <source>## Open Revo for Linux

Performance modes, charging profiles and keyboard settings for MECHREVO laptops on the Uniwill / TongFang platform — the same thing the vendor ControlCenter does in Windows.

Works through [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) (© TUXEDO Computers) with MECHREVO patches; the vendor-check patch comes from [mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms). Mode values were checked against [OpenRevo](https://github.com/faintonce/open-revo) for Windows.

**Warning:** the authors are not affiliated with MECHREVO, TongFang or TUXEDO and accept no responsibility for possible malfunctions. Use at your own risk.

Licence: GNU GPL v3 or later; driver: GNU GPL v2.</source>
      <translation>## Open Revo для Linux

Режимы производительности и профили заряда ноутбуков MECHREVO на платформе Uniwill / TongFang — то, что в Windows делает фирменный ControlCenter.

Работает через [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) (© TUXEDO Computers) с патчами для MECHREVO; патч проверки производителя — из пакета [mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms). Значения режимов сверены с [OpenRevo](https://github.com/faintonce/open-revo) для Windows.

**Внимание:** авторы не связаны с MECHREVO, TongFang и TUXEDO и не несут ответственности за возможные неполадки. Используйте на свой страх и риск.

Лицензия: GNU GPL v3 или новее; драйвер — GNU GPL v2.</translation>
    </message>
    <message id="settings.failed">
      <source>Language changed for this session only. Could not save settings.</source>
      <translation>Язык изменён только до закрытия приложения. Не удалось сохранить настройки.</translation>
    </message>
    <message id="err.limit_unsupported">
      <source>This model does not support a percentage limit. Use openrevo charge to select a profile.</source>
      <translation>лимит в процентах недоступен на этой модели. Для выбора профиля используйте openrevo charge</translation>
    </message>
    <message id="system.default_language">
      <source>System default</source>
      <translation>Системный</translation>
    </message>
  </context>
</TS>
