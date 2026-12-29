<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE TS>
<TS version="2.1" language="en" sourcelanguage="ru">
  <context>
    <name></name>
    <message id="app.no_daemon">
      <source>нет связи с демоном</source>
      <translation>no daemon connection</translation>
    </message>
    <message id="warn.daemon_down">
      <source>Демон не запущен: sudo systemctl start openrevod</source>
      <translation>Daemon not running: sudo systemctl start openrevod</translation>
    </message>
    <message id="warn.unsupported_model">
      <source>Модель вне списка поддерживаемых ноутбуков MECHREVO.</source>
      <translation>This model is not on the list of supported MECHREVO laptops.</translation>
    </message>
    <message id="nav.perf">
      <source>Производительность</source>
      <translation>Performance</translation>
    </message>
    <message id="nav.battery">
      <source>Батарея</source>
      <translation>Battery</translation>
    </message>
    <message id="nav.keys">
      <source>Клавиатура</source>
      <translation>Keyboard</translation>
    </message>
    <message id="nav.system">
      <source>Система</source>
      <translation>System</translation>
    </message>
    <message id="nav.about">
      <source>О программе</source>
      <translation>About</translation>
    </message>
    <message id="tray.mode">
      <source>Режим: %1</source>
      <translation>Mode: %1</translation>
    </message>
    <message id="tray.no_daemon">
      <source>Нет связи с демоном</source>
      <translation>No connection to daemon</translation>
    </message>
    <message id="tray.battery">
      <source>Батарея: %1%</source>
      <translation>Battery: %1%</translation>
    </message>
    <message id="tray.charge_up_to">
      <source>заряд до %1%</source>
      <translation>charging up to %1%</translation>
    </message>
    <message id="tray.kbd">
      <source>Подсветка клавиатуры</source>
      <translation>Keyboard backlight</translation>
    </message>
    <message id="tray.hide">
      <source>Скрыть окно</source>
      <translation>Hide window</translation>
    </message>
    <message id="tray.show">
      <source>Открыть окно</source>
      <translation>Show window</translation>
    </message>
    <message id="tray.quit">
      <source>Выход</source>
      <translation>Quit</translation>
    </message>
    <message id="fanmax.title">
      <source>Вентиляторы на максимум</source>
      <translation>Fans at maximum</translation>
    </message>
    <message id="mode.office">
      <source>Офис</source>
      <translation>Office</translation>
    </message>
    <message id="mode.balanced">
      <source>Баланс</source>
      <translation>Balanced</translation>
    </message>
    <message id="mode.turbo">
      <source>Турбо</source>
      <translation>Turbo</translation>
    </message>
    <message id="mode.hint.office">
      <source>Тише и холоднее, дольше от батареи</source>
      <translation>Quieter and cooler, lasts longer on battery</translation>
    </message>
    <message id="mode.hint.balanced">
      <source>Обычная работа</source>
      <translation>Everyday use</translation>
    </message>
    <message id="mode.hint.turbo">
      <source>Максимум мощности, вентиляторы громче</source>
      <translation>Maximum power, louder fans</translation>
    </message>
    <message id="mode.watts">
      <source>≈ %1 Вт</source>
      <translation>≈ %1 W</translation>
    </message>
    <message id="mode.limits_battery">
      <source>
CPU от батареи: %1 Вт, кратковременно до %2 Вт</source>
      <translation>
CPU on battery: %1 W, short boost to %2 W</translation>
    </message>
    <message id="mode.limits_ac">
      <source>
CPU от сети: %1 Вт, кратковременно до %2 Вт</source>
      <translation>
CPU on AC: %1 W, short boost to %2 W</translation>
    </message>
    <message id="perf.unknown_mode">
      <source>EC сообщает режим без названия: 0x%1</source>
      <translation>EC reports an unnamed mode: 0x%1</translation>
    </message>
    <message id="perf.cpu_power">
      <source>потребление CPU</source>
      <translation>CPU power</translation>
    </message>
    <message id="perf.frequency">
      <source>частота</source>
      <translation>frequency</translation>
    </message>
    <message id="perf.temperature">
      <source>температура</source>
      <translation>temperature</translation>
    </message>
    <message id="perf.fan">
      <source>вентилятор %1</source>
      <translation>fan %1</translation>
    </message>
    <message id="perf.fan_second">
      <source>второй</source>
      <translation>2</translation>
    </message>
    <message id="perf.fan_stopped">
      <source>стоит</source>
      <translation>stopped</translation>
    </message>
    <message id="fanmax.on">
      <source>Оба вентилятора на полных оборотах — громко, но ноутбук холоднее. После перезагрузки снова включится автоматика.</source>
      <translation>Both fans run at full speed: louder, but the laptop stays cooler. Automatic control returns after a reboot.</translation>
    </message>
    <message id="fanmax.off">
      <source>Для долгой тяжёлой нагрузки: игры, сборка, рендер. Обычно автоматика справляется сама.</source>
      <translation>For long heavy loads such as gaming, compiling or rendering. Automatic control usually copes on its own.</translation>
    </message>
    <message id="perf.measured_battery">
      <source>Замеры для этой платы при полной нагрузке от батареи. </source>
      <translation>Measurements for this board under full load on battery. </translation>
    </message>
    <message id="perf.measured_ac">
      <source>Замеры для этой платы при полной нагрузке от USB-C PD 100 Вт. </source>
      <translation>Measurements for this board under full load on 100 W USB-C PD. </translation>
    </message>
    <message id="perf.measured_suffix">
      <source>Мощность зависит от прошивки и источника питания.</source>
      <translation>Power depends on firmware and the power source.</translation>
    </message>
    <message id="perf.cli_hint">
      <source>Командой: openrevo perf office|balanced|turbo, openrevo fanmax on|off — можно назначить на сочетание клавиш.</source>
      <translation>From the command line: openrevo perf office|balanced|turbo, openrevo fanmax on|off — you can bind these to a keyboard shortcut.</translation>
    </message>
    <message id="charge.high_capacity">
      <source>Полный заряд</source>
      <translation>Full charge</translation>
    </message>
    <message id="charge.balanced">
      <source>Баланс</source>
      <translation>Balanced</translation>
    </message>
    <message id="charge.stationary">
      <source>Всегда от сети</source>
      <translation>Stationary</translation>
    </message>
    <message id="charge.hint.high_capacity">
      <source>Максимум времени работы без розетки — например, в дорогу</source>
      <translation>Maximum runtime away from the socket — for example, before a trip</translation>
    </message>
    <message id="charge.hint.balanced">
      <source>Хватит на обычный день, а батарея изнашивается медленнее</source>
      <translation>Enough for a normal day, and the battery wears more slowly</translation>
    </message>
    <message id="charge.hint.stationary">
      <source>Ноутбук почти всегда подключён к сети — батарея прослужит дольше всего</source>
      <translation>The laptop is almost always plugged in, so the battery will last the longest</translation>
    </message>
    <message id="batt.state.charging">
      <source>⚡ Заряжается</source>
      <translation>⚡ Charging</translation>
    </message>
    <message id="batt.state.discharging">
      <source>Разряжается</source>
      <translation>Discharging</translation>
    </message>
    <message id="batt.state.not_charging">
      <source>⏸ Не заряжается</source>
      <translation>⏸ Not charging</translation>
    </message>
    <message id="batt.state.full">
      <source>Заряжена</source>
      <translation>Full</translation>
    </message>
    <message id="batt.held_at">
      <source>⏸ Заряд держится на уровне %1%</source>
      <translation>⏸ Charge held at %1%</translation>
    </message>
    <message id="batt.on_ac">
      <source>от сети</source>
      <translation>on AC</translation>
    </message>
    <message id="batt.on_battery">
      <source>от батареи</source>
      <translation>on battery</translation>
    </message>
    <message id="batt.remaining">
      <source>осталось ~%1</source>
      <translation>about %1 left</translation>
    </message>
    <message id="batt.until_full">
      <source>до полной ~%1</source>
      <translation>about %1 until full</translation>
    </message>
    <message id="batt.energy_of">
      <source>%1 из %2 Вт·ч</source>
      <translation>%1 of %2 Wh</translation>
    </message>
    <message id="batt.design_capacity">
      <source>полная ёмкость %1% от паспортной (%2 Вт·ч)</source>
      <translation>full capacity %1% of design (%2 Wh)</translation>
    </message>
    <message id="batt.ec_charges_to">
      <source>EC заряжает до %1 из %2</source>
      <translation>EC charges to %1 of %2</translation>
    </message>
    <message id="batt.cycles">
      <source>циклов: %1</source>
      <translation>cycles: %1</translation>
    </message>
    <message id="batt.voltage_tip">
      <source>Батарея рассчитана на заряд до %1. Прошивка ноутбука снижает это напряжение, чтобы беречь батарею по мере износа, — и в батарею входит меньше энергии.</source>
      <translation>The battery is rated to charge up to %1. The laptop firmware lowers this voltage to preserve the battery as it ages, so less energy enters the battery.</translation>
    </message>
    <message id="batt.derating">
      <source>Прошивка недозаряжает батарею на %1 — поэтому полная ёмкость ниже паспортной, даже если сама батарея изношена меньше.</source>
      <translation>The firmware undercharges the battery by %1, so full capacity is below the rated value even if the battery itself has less wear.</translation>
    </message>
    <message id="batt.profile_title">
      <source>Профиль заряда</source>
      <translation>Charging profile</translation>
    </message>
    <message id="batt.upto">
      <source>до %1%</source>
      <translation>up to %1%</translation>
    </message>
    <message id="batt.custom_limit">
      <source>Сейчас задан свой лимит: заряд до %1% (командой openrevo limit). Выберите профиль, чтобы вернуться к обычным настройкам.</source>
      <translation>A custom limit is active: charge up to %1% (set with openrevo limit). Choose a profile to return to the usual settings.</translation>
    </message>
    <message id="batt.limit_tip">
      <source>Батарея стареет быстрее, если подолгу держать её заряженной до 100%. Если ноутбук в основном работает от розетки, выберите «Баланс» или «Всегда от сети»: зарядка остановится на нужном уровне, а ноутбук продолжит работать от сети. Перед поездкой включите «Полный заряд».

Если заряд уже выше выбранного уровня, он не сбрасывается — батарея просто не заряжается, пока не разрядится ниже. Настройка хранится в самом ноутбуке и работает, даже когда программа закрыта.</source>
      <translation>The battery ages faster if it is kept at 100% for long periods. If the laptop is mostly plugged in, choose Balanced or Stationary: charging stops at the selected level and the laptop keeps running from AC. Before a trip, choose Full charge.

If the charge is already above the selected level, it is not discharged — the battery simply stops charging until it drops below. The setting is stored in the laptop itself and works even when the app is closed.</translation>
    </message>
    <message id="batt.fw_note">
      <source>Уровень заряда для каждого профиля определяет прошивка ноутбука. В щадящих профилях индикатор может показывать 100% при меньшем запасе энергии. Задать точный процент на этой модели нельзя.</source>
      <translation>The laptop firmware determines the charge level for each profile. In gentler profiles, the indicator may show 100% with less energy stored. An exact percentage cannot be set on this model.</translation>
    </message>
    <message id="unit.w">
      <source>Вт</source>
      <translation>W</translation>
    </message>
    <message id="unit.ghz">
      <source>ГГц</source>
      <translation>GHz</translation>
    </message>
    <message id="unit.volt">
      <source>В</source>
      <translation>V</translation>
    </message>
    <message id="unit.wh">
      <source>Вт·ч</source>
      <translation>Wh</translation>
    </message>
    <message id="duration.hm">
      <source>%1 ч %2 мин</source>
      <translation>%1 h %2 min</translation>
    </message>
    <message id="duration.m">
      <source>%1 мин</source>
      <translation>%1 min</translation>
    </message>
    <message id="kbd.backlight">
      <source>Подсветка клавиатуры</source>
      <translation>Keyboard backlight</translation>
    </message>
    <message id="kbd.hint">
      <source>Яркость меняется и клавишей Fn на ноутбуке — программа её запомнит и вернёт после перезагрузки.</source>
      <translation>Brightness can also be changed with the Fn key on the laptop — the app remembers it and restores it after a reboot.</translation>
    </message>
    <message id="kbd.brightness">
      <source>Яркость</source>
      <translation>Brightness</translation>
    </message>
    <message id="kbd.color">
      <source>Цвет</source>
      <translation>Color</translation>
    </message>
    <message id="kbd.color.white">
      <source>Белый</source>
      <translation>White</translation>
    </message>
    <message id="kbd.color.red">
      <source>Красный</source>
      <translation>Red</translation>
    </message>
    <message id="kbd.color.orange">
      <source>Оранжевый</source>
      <translation>Orange</translation>
    </message>
    <message id="kbd.color.yellow">
      <source>Жёлтый</source>
      <translation>Yellow</translation>
    </message>
    <message id="kbd.color.green">
      <source>Зелёный</source>
      <translation>Green</translation>
    </message>
    <message id="kbd.color.cyan">
      <source>Бирюзовый</source>
      <translation>Cyan</translation>
    </message>
    <message id="kbd.color.blue">
      <source>Синий</source>
      <translation>Blue</translation>
    </message>
    <message id="kbd.color.purple">
      <source>Фиолетовый</source>
      <translation>Purple</translation>
    </message>
    <message id="kbd.fn_unsupported">
      <source>Fn Lock не поддерживается</source>
      <translation>Fn Lock is not supported</translation>
    </message>
    <message id="kbd.fn_on">
      <source>Верхний ряд работает как F1–F12, мультимедиа — с Fn.</source>
      <translation>The top row works as F1–F12; media functions use Fn.</translation>
    </message>
    <message id="kbd.fn_off">
      <source>Верхний ряд — мультимедиа и яркость, F1–F12 — с Fn.</source>
      <translation>The top row controls media and brightness; F1–F12 require Fn.</translation>
    </message>
    <message id="kbd.cli_hint">
      <source>Командой: &lt;tt&gt;openrevo fnlock toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd color blue&lt;/tt&gt;.</source>
      <translation>From the command line: &lt;tt&gt;openrevo fnlock toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd toggle&lt;/tt&gt;, &lt;tt&gt;openrevo kbd color blue&lt;/tt&gt;.</translation>
    </message>
    <message id="system.language">
      <source>Язык интерфейса</source>
      <translation>Interface language</translation>
    </message>
    <message id="system.language_hint">
      <source>Применяется сразу и запоминается.</source>
      <translation>Applies immediately and is remembered.</translation>
    </message>
    <message id="system.power">
      <source>Питание</source>
      <translation>Power</translation>
    </message>
    <message id="system.usb_title">
      <source>USB при выключенном ноутбуке</source>
      <translation>USB power while powered off</translation>
    </message>
    <message id="system.usb_hint">
      <source>Порты USB дают питание, когда ноутбук выключен, — можно заряжать телефон. От батареи это расходует заряд.</source>
      <translation>USB ports stay powered while the laptop is off, so you can charge a phone. On battery, this drains the battery.</translation>
    </message>
    <message id="system.boot_title">
      <source>Включаться при подключении зарядки</source>
      <translation>Power on when the charger is connected</translation>
    </message>
    <message id="system.boot_hint">
      <source>Ноутбук сам включится, как только к нему подключат зарядку.</source>
      <translation>The laptop turns itself on as soon as a charger is connected.</translation>
    </message>
    <message id="system.info">
      <source>Сведения о системе</source>
      <translation>System information</translation>
    </message>
    <message id="system.vendor">
      <source>Производитель</source>
      <translation>Vendor</translation>
    </message>
    <message id="system.model">
      <source>Модель</source>
      <translation>Model</translation>
    </message>
    <message id="system.board">
      <source>Плата</source>
      <translation>Board</translation>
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
      <source>Серийный номер</source>
      <translation>Serial number</translation>
    </message>
    <message id="system.colon">
      <source>: </source>
      <translation>: </translation>
    </message>
    <message id="system.backend">
      <source>Бэкенд: %1</source>
      <translation>Backend: %1</translation>
    </message>
    <message id="backend.mock">
      <source>mock (эмуляция WUJIE 15X)</source>
      <translation>mock (WUJIE 15X emulation)</translation>
    </message>
    <message id="backend.modes">
      <source>%1 режима</source>
      <translation>%1 modes</translation>
    </message>
    <message id="err.connection">
      <source>нет связи с демоном openrevod (%1): %2</source>
      <translation>cannot reach the openrevod daemon (%1): %2</translation>
    </message>
    <message id="err.bad_reply">
      <source>непонятный ответ демона: %1: %2</source>
      <translation>unexpected daemon response: %1: %2</translation>
    </message>
    <message id="err.bad_request">
      <source>неверный запрос: %1</source>
      <translation>invalid request: %1</translation>
    </message>
    <message id="err.driver_missing">
      <source>нет /dev/tuxedo_io (%1): модуль tuxedo_io не загружен или драйвер не собран под это ядро</source>
      <translation>missing /dev/tuxedo_io (%1): the tuxedo_io module is not loaded or the driver is not built for this kernel</translation>
    </message>
    <message id="err.not_uniwill">
      <source>tuxedo_io не нашёл интерфейс Uniwill: это не ноутбук на платформе Uniwill</source>
      <translation>tuxedo_io did not find the Uniwill interface: this is not a Uniwill-platform laptop</translation>
    </message>
    <message id="err.no_ec_mem">
      <source>окно памяти EC недоступно</source>
      <translation>the EC memory window is unavailable</translation>
    </message>
    <message id="err.ioctl_unsupported">
      <source>ioctl %1: драйвер не поддерживает это для этой модели (%2)</source>
      <translation>ioctl %1: the driver does not support this on this model (%2)</translation>
    </message>
    <message id="err.no_kbd_led">
      <source>нет подсветки клавиатуры в /sys/class/leds</source>
      <translation>no keyboard backlight in /sys/class/leds</translation>
    </message>
    <message id="err.no_path">
      <source>нет %1</source>
      <translation>missing %1</translation>
    </message>
    <message id="err.no_charge_profiles">
      <source>драйвер не поддерживает профили заряда для этой модели</source>
      <translation>the driver does not support charging profiles for this model</translation>
    </message>
    <message id="err.unknown_charge_profile">
      <source>неизвестный профиль заряда «%1»</source>
      <translation>unknown charging profile “%1”</translation>
    </message>
    <message id="err.single_color">
      <source>подсветка одноцветная</source>
      <translation>the backlight is single-color</translation>
    </message>
    <message id="err.no_battery_cycles">
      <source>EC не отдал число циклов</source>
      <translation>EC did not report the cycle count</translation>
    </message>
    <message id="err.bad_voltage">
      <source>EC отдал неправдоподобное напряжение заряда</source>
      <translation>EC reported an implausible charging voltage</translation>
    </message>
    <message id="err.profile_not_applied">
      <source>профиль заряда «%1» не включился: стоит «%2»</source>
      <translation>charging profile “%1” did not apply; it is set to “%2”</translation>
    </message>
    <message id="err.limit_range">
      <source>лимит заряда %1%: допустимо от %2 до %3</source>
      <translation>charge limit %1%: allowed range is %2 to %3</translation>
    </message>
    <message id="err.limit_not_written">
      <source>лимит заряда %1% не записался: EC сообщает %2%</source>
      <translation>charge limit %1% was not written: EC reports %2%</translation>
    </message>
    <message id="err.limit_not_enabled">
      <source>лимит заряда %1% записан, но EC его не включил (0x0742 бит 2 = 0)</source>
      <translation>charge limit %1% was written, but EC did not enable it (0x0742 bit 2 = 0)</translation>
    </message>
    <message id="err.mode_not_applied">
      <source>режим «%1» не включился: EC сообщает 0x%2</source>
      <translation>mode “%1” did not apply: EC reports 0x%2</translation>
    </message>
    <message id="err.fan_not_enabled">
      <source>вентиляторы на максимум: EC не включил</source>
      <translation>fans at maximum: EC did not enable them</translation>
    </message>
    <message id="err.fan_not_disabled">
      <source>вентиляторы на максимум: EC не выключил</source>
      <translation>fans at maximum: EC did not disable them</translation>
    </message>
    <message id="err.no_modes_board">
      <source>драйвер не включил режимы для платы «%1» — переключение режимов недоступно</source>
      <translation>the driver did not enable modes for board “%1” — mode switching is unavailable</translation>
    </message>
    <message id="err.no_modes">
      <source>драйвер не включил режимы для этой платы (нужен патч с её именем, см. docs/HARDWARE.md)</source>
      <translation>the driver did not enable modes for this board (a patch containing its name is required, see docs/HARDWARE.md)</translation>
    </message>
    <message id="err.prefix.perf">
      <source>режим: </source>
      <translation>mode: </translation>
    </message>
    <message id="err.prefix.charge_profile">
      <source>профиль заряда: </source>
      <translation>charging profile: </translation>
    </message>
    <message id="err.prefix.charge_limit">
      <source>лимит заряда: </source>
      <translation>charge limit: </translation>
    </message>
    <message id="about.text">
      <source>## Open Revo для Linux

Режимы производительности и профили заряда ноутбуков MECHREVO на платформе Uniwill / TongFang — то, что в Windows делает фирменный ControlCenter.

Работает через [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) (© TUXEDO Computers) с патчами для MECHREVO; патч проверки производителя — из пакета [mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms). Значения режимов сверены с [OpenRevo](https://github.com/faintonce/open-revo) для Windows.

**Внимание:** авторы не связаны с MECHREVO, TongFang и TUXEDO и не несут ответственности за возможные неполадки. Используйте на свой страх и риск.

Лицензия: GNU GPL v3 или новее; драйвер — GNU GPL v2.</source>
      <translation>## Open Revo for Linux

Performance modes, charging profiles and keyboard settings for MECHREVO laptops on the Uniwill / TongFang platform — the same thing the vendor ControlCenter does in Windows.

Works through [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) (© TUXEDO Computers) with MECHREVO patches; the vendor-check patch comes from [mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms). Mode values were checked against [OpenRevo](https://github.com/faintonce/open-revo) for Windows.

**Warning:** the authors are not affiliated with MECHREVO, TongFang or TUXEDO and accept no responsibility for possible malfunctions. Use at your own risk.

Licence: GNU GPL v3 or later; driver: GNU GPL v2.</translation>
    </message>
    <message id="settings.failed">
      <source>Язык изменён только до закрытия приложения. Не удалось сохранить настройки.</source>
      <translation>Language changed for this session only. Could not save settings.</translation>
    </message>
    <message id="err.limit_unsupported">
      <source>лимит в процентах недоступен на этой модели. Для выбора профиля используйте openrevo charge</source>
      <translation>This model does not support a percentage limit. Use openrevo charge to select a profile.</translation>
    </message>
  </context>
</TS>
