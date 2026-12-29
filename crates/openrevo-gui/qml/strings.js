.pragma library

// Языки интерфейса. Названия не переводятся: их выбирают по себе.
var languages = [
    { code: "ru", name: "Русский" },
    { code: "en", name: "English" },
    { code: "zh", name: "中文" }
]

// Строки интерфейса: ключ → {ru, en, zh}. Плейсхолдеры %1, %2…
var strings = {
    "app.no_daemon": {
        ru: "нет связи с демоном", en: "no daemon connection", zh: "未连接守护进程"
    },
    "warn.daemon_down": {
        ru: "Демон не запущен: sudo systemctl start openrevod",
        en: "Daemon not running: sudo systemctl start openrevod",
        zh: "守护进程未运行：sudo systemctl start openrevod"
    },
    "warn.unsupported_model": {
        ru: "Модель вне списка поддерживаемых ноутбуков MECHREVO.",
        en: "This model is not on the list of supported MECHREVO laptops.",
        zh: "此机型不在支持的 MECHREVO 笔记本列表中。"
    },

    "nav.perf": { ru: "Производительность", en: "Performance", zh: "性能" },
    "nav.battery": { ru: "Батарея", en: "Battery", zh: "电池" },
    "nav.keys": { ru: "Клавиатура", en: "Keyboard", zh: "键盘" },
    "nav.system": { ru: "Система", en: "System", zh: "系统" },
    "nav.about": { ru: "О программе", en: "About", zh: "关于" },

    "tray.mode": { ru: "Режим: %1", en: "Mode: %1", zh: "模式：%1" },
    "tray.no_daemon": { ru: "Нет связи с демоном", en: "No connection to daemon", zh: "未连接守护进程" },
    "tray.battery": { ru: "Батарея: %1%", en: "Battery: %1%", zh: "电池：%1%" },
    "tray.charge_up_to": { ru: "заряд до %1%", en: "charging up to %1%", zh: "充电上限 %1%" },
    "tray.kbd": { ru: "Подсветка клавиатуры", en: "Keyboard backlight", zh: "键盘背光" },
    "tray.hide": { ru: "Скрыть окно", en: "Hide window", zh: "隐藏窗口" },
    "tray.show": { ru: "Открыть окно", en: "Show window", zh: "显示窗口" },
    "tray.quit": { ru: "Выход", en: "Quit", zh: "退出" },
    "fanmax.title": { ru: "Вентиляторы на максимум", en: "Fans at maximum", zh: "风扇全速" },

    "mode.office": { ru: "Офис", en: "Office", zh: "办公" },
    "mode.balanced": { ru: "Баланс", en: "Balanced", zh: "均衡" },
    "mode.turbo": { ru: "Турбо", en: "Turbo", zh: "极速" },
    "mode.hint.office": {
        ru: "Тише и холоднее, дольше от батареи",
        en: "Quieter and cooler, lasts longer on battery",
        zh: "更安静、更凉爽，续航更久"
    },
    "mode.hint.balanced": { ru: "Обычная работа", en: "Everyday use", zh: "日常使用" },
    "mode.hint.turbo": {
        ru: "Максимум мощности, вентиляторы громче",
        en: "Maximum power, louder fans",
        zh: "最大性能，风扇更响"
    },
    "mode.watts": { ru: "≈ %1 Вт", en: "≈ %1 W", zh: "≈ %1 W" },
    "mode.limits_battery": {
        ru: "\nCPU от батареи: %1 Вт, кратковременно до %2 Вт",
        en: "\nCPU on battery: %1 W, short boost to %2 W",
        zh: "\nCPU（电池）：%1 W，短时可达 %2 W"
    },
    "mode.limits_ac": {
        ru: "\nCPU от сети: %1 Вт, кратковременно до %2 Вт",
        en: "\nCPU on AC: %1 W, short boost to %2 W",
        zh: "\nCPU（交流电）：%1 W，短时可达 %2 W"
    },
    "perf.unknown_mode": {
        ru: "EC сообщает режим без названия: 0x%1",
        en: "EC reports an unnamed mode: 0x%1",
        zh: "EC 报告了无名称的模式：0x%1"
    },
    "perf.cpu_power": { ru: "потребление CPU", en: "CPU power", zh: "CPU 功耗" },
    "perf.frequency": { ru: "частота", en: "frequency", zh: "频率" },
    "perf.temperature": { ru: "температура", en: "temperature", zh: "温度" },
    "perf.fan": { ru: "вентилятор %1", en: "fan %1", zh: "风扇 %1" },
    "perf.fan_second": { ru: "второй", en: "2", zh: "2" },
    "perf.fan_stopped": { ru: "стоит", en: "stopped", zh: "停转" },
    "fanmax.on": {
        ru: "Оба вентилятора на полных оборотах — громко, но ноутбук холоднее. После перезагрузки снова включится автоматика.",
        en: "Both fans run at full speed: louder, but the laptop stays cooler. Automatic control returns after a reboot.",
        zh: "两个风扇全速运转——噪音更大，但笔记本更凉爽。重启后恢复自动控制。"
    },
    "fanmax.off": {
        ru: "Для долгой тяжёлой нагрузки: игры, сборка, рендер. Обычно автоматика справляется сама.",
        en: "For long heavy loads such as gaming, compiling or rendering. Automatic control usually copes on its own.",
        zh: "适合长时间高负载：游戏、编译、渲染。通常自动控制已足够。"
    },
    "perf.measured_battery": {
        ru: "Замеры для этой платы при полной нагрузке от батареи. ",
        en: "Measurements for this board under full load on battery. ",
        zh: "本主板在电池供电满载时的实测数据。"
    },
    "perf.measured_ac": {
        ru: "Замеры для этой платы при полной нагрузке от USB-C PD 100 Вт. ",
        en: "Measurements for this board under full load on 100 W USB-C PD. ",
        zh: "本主板在 100 W USB-C PD 供电满载时的实测数据。"
    },
    "perf.measured_suffix": {
        ru: "Мощность зависит от прошивки и источника питания.",
        en: "Power depends on firmware and the power source.",
        zh: "功耗取决于固件和供电方式。"
    },
    "perf.cli_hint": {
        ru: "Командой: openrevo perf office|balanced|turbo, openrevo fanmax on|off — можно назначить на сочетание клавиш.",
        en: "From the command line: openrevo perf office|balanced|turbo, openrevo fanmax on|off — you can bind these to a keyboard shortcut.",
        zh: "命令行：openrevo perf office|balanced|turbo、openrevo fanmax on|off —— 可绑定到键盘快捷键。"
    },

    "charge.high_capacity": { ru: "Полный заряд", en: "Full charge", zh: "充满" },
    "charge.balanced": { ru: "Баланс", en: "Balanced", zh: "均衡" },
    "charge.stationary": { ru: "Всегда от сети", en: "Stationary", zh: "始终接电源" },
    "charge.hint.high_capacity": {
        ru: "Максимум времени работы без розетки — например, в дорогу",
        en: "Maximum runtime away from the socket — for example, before a trip",
        zh: "离电使用时间最长——例如出行前"
    },
    "charge.hint.balanced": {
        ru: "Хватит на обычный день, а батарея изнашивается медленнее",
        en: "Enough for a normal day, and the battery wears more slowly",
        zh: "满足日常一天使用，同时减缓电池损耗"
    },
    "charge.hint.stationary": {
        ru: "Ноутбук почти всегда подключён к сети — батарея прослужит дольше всего",
        en: "The laptop is almost always plugged in, so the battery will last the longest",
        zh: "笔记本几乎一直插电，电池寿命最长"
    },

    "batt.state.charging": { ru: "⚡ Заряжается", en: "⚡ Charging", zh: "⚡ 正在充电" },
    "batt.state.discharging": { ru: "Разряжается", en: "Discharging", zh: "正在放电" },
    "batt.state.not_charging": { ru: "⏸ Не заряжается", en: "⏸ Not charging", zh: "⏸ 未充电" },
    "batt.state.full": { ru: "Заряжена", en: "Full", zh: "已充满" },
    "batt.held_at": {
        ru: "⏸ Заряд держится на уровне %1%",
        en: "⏸ Charge held at %1%",
        zh: "⏸ 电量保持在 %1%"
    },
    "batt.on_ac": { ru: "от сети", en: "on AC", zh: "交流供电" },
    "batt.on_battery": { ru: "от батареи", en: "on battery", zh: "电池供电" },
    "batt.remaining": { ru: "осталось ~%1", en: "about %1 left", zh: "约剩余 %1" },
    "batt.until_full": { ru: "до полной ~%1", en: "about %1 until full", zh: "充满约需 %1" },
    "batt.energy_of": { ru: "%1 из %2 Вт·ч", en: "%1 of %2 Wh", zh: "%1 / %2 Wh" },
    "batt.design_capacity": {
        ru: "полная ёмкость %1% от паспортной (%2 Вт·ч)",
        en: "full capacity %1% of design (%2 Wh)",
        zh: "当前满容量为设计容量的 %1%（%2 Wh）"
    },
    "batt.ec_charges_to": {
        ru: "EC заряжает до %1 из %2",
        en: "EC charges to %1 of %2",
        zh: "EC 充电至 %1（满充 %2）"
    },
    "batt.cycles": { ru: "циклов: %1", en: "cycles: %1", zh: "循环次数：%1" },
    "batt.voltage_tip": {
        ru: "Батарея рассчитана на заряд до %1. Прошивка ноутбука снижает это напряжение, чтобы беречь батарею по мере износа, — и в батарею входит меньше энергии.",
        en: "The battery is rated to charge up to %1. The laptop firmware lowers this voltage to preserve the battery as it ages, so less energy enters the battery.",
        zh: "电池设计充电电压为 %1。笔记本固件会随着电池老化降低该电压以保护电池，因此充入电池的能量会减少。"
    },
    "batt.derating": {
        ru: "Прошивка недозаряжает батарею на %1 — поэтому полная ёмкость ниже паспортной, даже если сама батарея изношена меньше.",
        en: "The firmware undercharges the battery by %1, so full capacity is below the rated value even if the battery itself has less wear.",
        zh: "固件欠充 %1，因此即使电池本身损耗较小，满容量也会低于标称值。"
    },
    "batt.profile_title": { ru: "Профиль заряда", en: "Charging profile", zh: "充电配置" },
    "batt.upto": { ru: "до %1%", en: "up to %1%", zh: "最高 %1%" },
    "batt.custom_limit": {
        ru: "Сейчас задан свой лимит: заряд до %1% (командой openrevo limit). Выберите профиль, чтобы вернуться к обычным настройкам.",
        en: "A custom limit is active: charge up to %1% (set with openrevo limit). Choose a profile to return to the usual settings.",
        zh: "当前使用自定义上限：充至 %1%（通过 openrevo limit 设置）。选择任一配置可恢复常规设置。"
    },
    "batt.limit_tip": {
        ru: "Батарея стареет быстрее, если подолгу держать её заряженной до 100%. Если ноутбук в основном работает от розетки, выберите «Баланс» или «Всегда от сети»: зарядка остановится на нужном уровне, а ноутбук продолжит работать от сети. Перед поездкой включите «Полный заряд».\n\nЕсли заряд уже выше выбранного уровня, он не сбрасывается — батарея просто не заряжается, пока не разрядится ниже. Настройка хранится в самом ноутбуке и работает, даже когда программа закрыта.",
        en: "The battery ages faster if it is kept at 100% for long periods. If the laptop is mostly plugged in, choose Balanced or Stationary: charging stops at the selected level and the laptop keeps running from AC. Before a trip, choose Full charge.\n\nIf the charge is already above the selected level, it is not discharged — the battery simply stops charging until it drops below. The setting is stored in the laptop itself and works even when the app is closed.",
        zh: "长期保持 100% 电量会加速电池老化。如果笔记本大多插电使用，请选择“均衡”或“始终接电源”：充电会停在设定电量，笔记本继续由电源供电。出行前再选择“充满”。\n\n如果当前电量已高于所选阈值，不会主动放电——电池只是停止充电，直到电量低于阈值。该设置保存在笔记本内部，即使程序关闭也仍然有效。"
    },
    "batt.fw_note": {
        ru: "Уровень заряда для каждого профиля определяет прошивка ноутбука. В щадящих профилях индикатор может показывать 100% при меньшем запасе энергии. Задать точный процент на этой модели нельзя.",
        en: "The laptop firmware determines the charge level for each profile. In gentler profiles, the indicator may show 100% with less energy stored. An exact percentage cannot be set on this model.",
        zh: "每个配置的充电电量由笔记本固件决定。在保护模式下，电量指示可能显示 100%，实际储电量却更少。此机型无法设置精确百分比。"
    },

    "unit.w": { ru: "Вт", en: "W", zh: "W" },
    "unit.ghz": { ru: "ГГц", en: "GHz", zh: "GHz" },
    "unit.volt": { ru: "В", en: "V", zh: "V" },
    "unit.wh": { ru: "Вт·ч", en: "Wh", zh: "Wh" },
    "duration.hm": { ru: "%1 ч %2 мин", en: "%1 h %2 min", zh: "%1 小时 %2 分钟" },
    "duration.m": { ru: "%1 мин", en: "%1 min", zh: "%1 分钟" },

    "kbd.backlight": { ru: "Подсветка клавиатуры", en: "Keyboard backlight", zh: "键盘背光" },
    "kbd.hint": {
        ru: "Яркость меняется и клавишей Fn на ноутбуке — программа её запомнит и вернёт после перезагрузки.",
        en: "Brightness can also be changed with the Fn key on the laptop — the app remembers it and restores it after a reboot.",
        zh: "也可以使用笔记本上的 Fn 键调节亮度——程序会记住设置并在重启后恢复。"
    },
    "kbd.brightness": { ru: "Яркость", en: "Brightness", zh: "亮度" },
    "kbd.color": { ru: "Цвет", en: "Color", zh: "颜色" },
    "kbd.color.white": { ru: "Белый", en: "White", zh: "白色" },
    "kbd.color.red": { ru: "Красный", en: "Red", zh: "红色" },
    "kbd.color.orange": { ru: "Оранжевый", en: "Orange", zh: "橙色" },
    "kbd.color.yellow": { ru: "Жёлтый", en: "Yellow", zh: "黄色" },
    "kbd.color.green": { ru: "Зелёный", en: "Green", zh: "绿色" },
    "kbd.color.cyan": { ru: "Бирюзовый", en: "Cyan", zh: "青色" },
    "kbd.color.blue": { ru: "Синий", en: "Blue", zh: "蓝色" },
    "kbd.color.purple": { ru: "Фиолетовый", en: "Purple", zh: "紫色" },
    "kbd.fn_unsupported": {
        ru: "Fn Lock не поддерживается",
        en: "Fn Lock is not supported",
        zh: "不支持 Fn Lock"
    },
    "kbd.fn_on": {
        ru: "Верхний ряд работает как F1–F12, мультимедиа — с Fn.",
        en: "The top row works as F1–F12; media functions use Fn.",
        zh: "顶排按键作为 F1–F12 使用，多媒体功能需配合 Fn。"
    },
    "kbd.fn_off": {
        ru: "Верхний ряд — мультимедиа и яркость, F1–F12 — с Fn.",
        en: "The top row controls media and brightness; F1–F12 require Fn.",
        zh: "顶排按键为多媒体和亮度控制，F1–F12 需配合 Fn。"
    },
    "kbd.cli_hint": {
        ru: "Командой: <tt>openrevo fnlock toggle</tt>, <tt>openrevo kbd toggle</tt>, <tt>openrevo kbd color blue</tt>.",
        en: "From the command line: <tt>openrevo fnlock toggle</tt>, <tt>openrevo kbd toggle</tt>, <tt>openrevo kbd color blue</tt>.",
        zh: "命令行：<tt>openrevo fnlock toggle</tt>、<tt>openrevo kbd toggle</tt>、<tt>openrevo kbd color blue</tt>。"
    },

    "system.language": { ru: "Язык интерфейса", en: "Interface language", zh: "界面语言" },
    "system.language_hint": {
        ru: "Применяется сразу и запоминается.",
        en: "Applies immediately and is remembered.",
        zh: "立即生效并会被记住。"
    },
    "system.power": { ru: "Питание", en: "Power", zh: "电源" },
    "system.usb_title": {
        ru: "USB при выключенном ноутбуке",
        en: "USB power while powered off",
        zh: "关机时 USB 供电"
    },
    "system.usb_hint": {
        ru: "Порты USB дают питание, когда ноутбук выключен, — можно заряжать телефон. От батареи это расходует заряд.",
        en: "USB ports stay powered while the laptop is off, so you can charge a phone. On battery, this drains the battery.",
        zh: "笔记本关机时 USB 端口仍可供电，可为手机充电。使用电池时会消耗电量。"
    },
    "system.boot_title": {
        ru: "Включаться при подключении зарядки",
        en: "Power on when the charger is connected",
        zh: "接通电源时自动开机"
    },
    "system.boot_hint": {
        ru: "Ноутбук сам включится, как только к нему подключат зарядку.",
        en: "The laptop turns itself on as soon as a charger is connected.",
        zh: "接通充电器后笔记本会自动开机。"
    },
    "system.info": { ru: "Сведения о системе", en: "System information", zh: "系统信息" },
    "system.vendor": { ru: "Производитель", en: "Vendor", zh: "厂商" },
    "system.model": { ru: "Модель", en: "Model", zh: "型号" },
    "system.board": { ru: "Плата", en: "Board", zh: "主板" },
    "system.bios": { ru: "BIOS", en: "BIOS", zh: "BIOS" },
    "system.ec": { ru: "EC", en: "EC", zh: "EC" },
    "system.serial": { ru: "Серийный номер", en: "Serial number", zh: "序列号" },
    "system.colon": { ru: ": ", en: ": ", zh: "：" },
    "system.backend": { ru: "Бэкенд: %1", en: "Backend: %1", zh: "后端：%1" },
    "backend.mock": {
        ru: "mock (эмуляция WUJIE 15X)",
        en: "mock (WUJIE 15X emulation)",
        zh: "mock（模拟 WUJIE 15X）"
    },
    "backend.modes": { ru: "%1 режима", en: "%1 modes", zh: "%1 种模式" },

    "err.connection": {
        ru: "нет связи с демоном openrevod (%1): %2",
        en: "cannot reach the openrevod daemon (%1): %2",
        zh: "无法连接 openrevod 守护进程（%1）：%2"
    },
    "err.bad_reply": {
        ru: "непонятный ответ демона: %1: %2",
        en: "unexpected daemon response: %1: %2",
        zh: "守护进程响应无法解析：%1：%2"
    },
    "err.bad_request": {
        ru: "неверный запрос: %1",
        en: "invalid request: %1",
        zh: "无效请求：%1"
    },
    "err.driver_missing": {
        ru: "нет /dev/tuxedo_io (%1): модуль tuxedo_io не загружен или драйвер не собран под это ядро",
        en: "missing /dev/tuxedo_io (%1): the tuxedo_io module is not loaded or the driver is not built for this kernel",
        zh: "缺少 /dev/tuxedo_io（%1）：未加载 tuxedo_io 模块，或驱动未针对当前内核构建"
    },
    "err.not_uniwill": {
        ru: "tuxedo_io не нашёл интерфейс Uniwill: это не ноутбук на платформе Uniwill",
        en: "tuxedo_io did not find the Uniwill interface: this is not a Uniwill-platform laptop",
        zh: "tuxedo_io 未找到 Uniwill 接口：这不是 Uniwill 平台笔记本"
    },
    "err.no_ec_mem": {
        ru: "окно памяти EC недоступно",
        en: "the EC memory window is unavailable",
        zh: "EC 内存窗口不可用"
    },
    "err.ioctl_unsupported": {
        ru: "ioctl %1: драйвер не поддерживает это для этой модели (%2)",
        en: "ioctl %1: the driver does not support this on this model (%2)",
        zh: "ioctl %1：驱动不支持此机型的该功能（%2）"
    },
    "err.no_kbd_led": {
        ru: "нет подсветки клавиатуры в /sys/class/leds",
        en: "no keyboard backlight in /sys/class/leds",
        zh: "/sys/class/leds 中没有键盘背光"
    },
    "err.no_path": { ru: "нет %1", en: "missing %1", zh: "缺少 %1" },
    "err.no_charge_profiles": {
        ru: "драйвер не поддерживает профили заряда для этой модели",
        en: "the driver does not support charging profiles for this model",
        zh: "驱动不支持此机型的充电配置"
    },
    "err.unknown_charge_profile": {
        ru: "неизвестный профиль заряда «%1»",
        en: "unknown charging profile “%1”",
        zh: "未知充电配置“%1”"
    },
    "err.single_color": {
        ru: "подсветка одноцветная",
        en: "the backlight is single-color",
        zh: "背光为单色"
    },
    "err.no_battery_cycles": {
        ru: "EC не отдал число циклов",
        en: "EC did not report the cycle count",
        zh: "EC 未提供循环次数"
    },
    "err.bad_voltage": {
        ru: "EC отдал неправдоподобное напряжение заряда",
        en: "EC reported an implausible charging voltage",
        zh: "EC 报告的充电电压不合理"
    },
    "err.profile_not_applied": {
        ru: "профиль заряда «%1» не включился: стоит «%2»",
        en: "charging profile “%1” did not apply; it is set to “%2”",
        zh: "充电配置“%1”未生效，当前为“%2”"
    },
    "err.limit_range": {
        ru: "лимит заряда %1%: допустимо от %2 до %3",
        en: "charge limit %1%: allowed range is %2 to %3",
        zh: "充电上限 %1%：允许范围为 %2 至 %3"
    },
    "err.limit_not_written": {
        ru: "лимит заряда %1% не записался: EC сообщает %2%",
        en: "charge limit %1% was not written: EC reports %2%",
        zh: "充电上限 %1% 未写入：EC 报告 %2%"
    },
    "err.limit_not_enabled": {
        ru: "лимит заряда %1% записан, но EC его не включил (0x0742 бит 2 = 0)",
        en: "charge limit %1% was written, but EC did not enable it (0x0742 bit 2 = 0)",
        zh: "充电上限 %1% 已写入，但 EC 未启用（0x0742 位 2 = 0）"
    },
    "err.mode_not_applied": {
        ru: "режим «%1» не включился: EC сообщает 0x%2",
        en: "mode “%1” did not apply: EC reports 0x%2",
        zh: "模式“%1”未生效：EC 报告 0x%2"
    },
    "err.fan_not_enabled": {
        ru: "вентиляторы на максимум: EC не включил",
        en: "fans at maximum: EC did not enable them",
        zh: "风扇全速：EC 未启用"
    },
    "err.fan_not_disabled": {
        ru: "вентиляторы на максимум: EC не выключил",
        en: "fans at maximum: EC did not disable them",
        zh: "风扇全速：EC 未停用"
    },
    "err.no_modes_board": {
        ru: "драйвер не включил режимы для платы «%1» — переключение режимов недоступно",
        en: "the driver did not enable modes for board “%1” — mode switching is unavailable",
        zh: "驱动未为主板“%1”启用模式——无法切换模式"
    },
    "err.no_modes": {
        ru: "драйвер не включил режимы для этой платы (нужен патч с её именем, см. docs/HARDWARE.md)",
        en: "the driver did not enable modes for this board (a patch containing its name is required, see docs/HARDWARE.md)",
        zh: "驱动未为此主板启用模式（需要包含其名称的补丁，见 docs/HARDWARE.md）"
    },
    "err.unknown_mode": {
        ru: "неизвестный режим: %1",
        en: "unknown mode: %1",
        zh: "未知模式：%1"
    },
    "err.prefix.perf": { ru: "режим: ", en: "mode: ", zh: "模式：" },
    "err.prefix.charge_profile": {
        ru: "профиль заряда: ", en: "charging profile: ", zh: "充电配置："
    },
    "err.prefix.charge_limit": {
        ru: "лимит заряда: ", en: "charge limit: ", zh: "充电上限："
    },

    "about.text": {
        ru: "## Open Revo для Linux\n\n" +
            "Режимы производительности и профили заряда ноутбуков MECHREVO на платформе " +
            "Uniwill / TongFang — то, что в Windows делает фирменный ControlCenter.\n\n" +
            "Работает через [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) " +
            "(© TUXEDO Computers) с патчами для MECHREVO; патч проверки производителя — из пакета " +
            "[mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms). " +
            "Значения режимов сверены с [OpenRevo](https://github.com/faintonce/open-revo) для Windows.\n\n" +
            "**Внимание:** авторы не связаны с MECHREVO, TongFang и TUXEDO и не несут ответственности " +
            "за возможные неполадки. Используйте на свой страх и риск.\n\n" +
            "Лицензия: GNU GPL v3 или новее; драйвер — GNU GPL v2.",
        en: "## Open Revo for Linux\n\n" +
            "Performance modes, charging profiles and keyboard settings for MECHREVO laptops on the " +
            "Uniwill / TongFang platform — the same thing the vendor ControlCenter does in Windows.\n\n" +
            "Works through [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) " +
            "(© TUXEDO Computers) with MECHREVO patches; the vendor-check patch comes from " +
            "[mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms). " +
            "Mode values were checked against [OpenRevo](https://github.com/faintonce/open-revo) for Windows.\n\n" +
            "**Warning:** the authors are not affiliated with MECHREVO, TongFang or TUXEDO and accept no " +
            "responsibility for possible malfunctions. Use at your own risk.\n\n" +
            "Licence: GNU GPL v3 or later; driver: GNU GPL v2.",
        zh: "## Open Revo Linux 版\n\n" +
            "面向 Uniwill / TongFang 平台 MECHREVO 笔记本的性能模式、充电配置和键盘设置——" +
            "相当于 Windows 下的厂商 ControlCenter。\n\n" +
            "通过带有 MECHREVO 补丁的 [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers)" +
            "（© TUXEDO Computers）工作；厂商检查补丁来自 " +
            "[mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms)。" +
            "模式数值已与 Windows 版 [OpenRevo](https://github.com/faintonce/open-revo) 核对。\n\n" +
            "**注意：** 作者与 MECHREVO、TongFang 和 TUXEDO 无关，不对可能发生的故障承担责任。" +
            "使用风险自负。\n\n" +
            "许可：GNU GPL v3 或更高版本；驱动：GNU GPL v2。"
    }
}

function tr(lang, key) {
    var entry = strings[key];
    return entry ? (entry[lang] !== undefined ? entry[lang] : entry.ru) : key;
}

function tf(lang, key) {
    var text = tr(lang, key);
    for (var i = 2; i < arguments.length; ++i)
        text = text.split("%" + (i - 1)).join(String(arguments[i]));
    return text;
}

// Демон и ядро отвечают по-русски. Переводим известные сообщения на лету,
// чтобы предупреждения в окне не оставались на другом языке.
function localize(lang, text) {
    if (!text || lang === "ru")
        return text;
    return text.split("\n").map(function (line) {
        return localizeLine(lang, line);
    }).join("\n");
}

function localizeLine(lang, line) {
    if (!line)
        return line;
    var m;

    if ((m = line.match(/^нет связи с демоном openrevod \((.*)\): (.*)$/)))
        return tf(lang, "err.connection", m[1], m[2]);
    if ((m = line.match(/^непонятный ответ демона: (.*): (.*)$/)))
        return tf(lang, "err.bad_reply", m[1], m[2]);
    if ((m = line.match(/^неверный запрос: (.*)$/)))
        return tf(lang, "err.bad_request", m[1]);
    if ((m = line.match(/^нет \/dev\/tuxedo_io \((.*)\): модуль tuxedo_io не загружен или драйвер не собран под это ядро$/)))
        return tf(lang, "err.driver_missing", m[1]);
    if ((m = line.match(/^ioctl (0x[0-9a-f]+): драйвер не поддерживает это для этой модели \((.*)\)$/)))
        return tf(lang, "err.ioctl_unsupported", m[1], m[2]);
    if ((m = line.match(/^режим: (.*)$/)))
        return tr(lang, "err.prefix.perf") + localizeLine(lang, m[1]);
    if ((m = line.match(/^профиль заряда: (.*)$/)))
        return tr(lang, "err.prefix.charge_profile") + localizeLine(lang, m[1]);
    if ((m = line.match(/^лимит заряда: (.*)$/)))
        return tr(lang, "err.prefix.charge_limit") + localizeLine(lang, m[1]);
    if ((m = line.match(/^режим «(.*)» не включился: EC сообщает 0x([0-9a-f]+)$/)))
        return tf(lang, "err.mode_not_applied", m[1], m[2]);
    if ((m = line.match(/^профиль заряда «(.*)» не включился: стоит «(.*)»$/)))
        return tf(lang, "err.profile_not_applied", m[1], m[2]);
    if ((m = line.match(/^лимит заряда (\d+)%: допустимо от (\d+) до (\d+)$/)))
        return tf(lang, "err.limit_range", m[1], m[2], m[3]);
    if ((m = line.match(/^лимит заряда (\d+)% не записался: EC сообщает (\d+)%$/)))
        return tf(lang, "err.limit_not_written", m[1], m[2]);
    if ((m = line.match(/^лимит заряда (\d+)% записан, но EC его не включил \(0x0742 бит 2 = 0\)$/)))
        return tf(lang, "err.limit_not_enabled", m[1]);
    if ((m = line.match(/^драйвер не включил режимы для платы «(.*)» — переключение режимов недоступно$/)))
        return tf(lang, "err.no_modes_board", m[1]);
    if ((m = line.match(/^неизвестный профиль заряда «(.*)»$/)))
        return tf(lang, "err.unknown_charge_profile", m[1]);
    if ((m = line.match(/^неизвестный режим: (.*)$/)))
        return tf(lang, "err.unknown_mode", m[1]);
    if ((m = line.match(/^нет (\/.*)$/)))
        return tf(lang, "err.no_path", m[1]);

    var exact = {
        "err.not_uniwill": true,
        "err.no_ec_mem": true,
        "err.no_kbd_led": true,
        "err.no_charge_profiles": true,
        "err.single_color": true,
        "err.no_battery_cycles": true,
        "err.bad_voltage": true,
        "err.fan_not_enabled": true,
        "err.fan_not_disabled": true,
        "err.no_modes": true
    };
    for (var key in exact) {
        if (line === strings[key].ru)
            return tr(lang, key);
    }
    return line;
}
