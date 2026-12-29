import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import Qt.labs.platform as Platform

import org.openrevo

ApplicationWindow {
    id: win

    width: 760
    height: 620
    minimumWidth: 560
    minimumHeight: 420
    // --tray starts minimized at login.
    visible: Qt.application.arguments.indexOf("--tray") < 0
    title: "Open Revo"

    Controller {
        id: ctl
        onShowRequested: win.showWindow()
    }

    readonly property string lang: ctl.language === "auto" ? ctl.systemLanguage : ctl.language
    onLangChanged: Qt.uiLanguage = win.lang

    // Keep the model alive while translating the first row. Replacing the
    // model resets ComboBox.currentIndex when the language changes.
    ListModel {
        id: languages
        ListElement { code: "auto"; name: qsTrId("system.default_language") }
        ListElement { code: "en"; name: "English" }
        ListElement { code: "ru"; name: "Русский" }
        ListElement { code: "zh"; name: "简体中文" }
    }

    function tr(key) {
        return qsTrId(key);
    }

    function formatText(text, args) {
        return text.replace(/%([1-9][0-9]*)/g, (token, n) =>
            n <= args.length ? String(args[n - 1]) : token);
    }

    function trf(key, ...args) {
        return formatText(win.tr(key), args);
    }

    function localize(json) {
        if (!json)
            return "";
        return JSON.parse(json).map(d => {
            const text = d.code ? win.tr(d.code) : "";
            const prefix = d.context ? win.tr(d.context) : "";
            if (!text || text === d.code || (d.context && prefix === d.context))
                return d.message;
            return prefix + formatText(text, d.args);
        }).join("\n");
    }

    function backendText(text) {
        if (text.startsWith("mock"))
            return win.tr("backend.mock");
        if (text.startsWith("tuxedo_io"))
            return "tuxedo_io (" + win.trf("backend.modes", ctl.profilesAvailable) + ")";
        return text;
    }

    function modeTitle(mode) {
        return mode ? win.tr("mode." + mode) : "?";
    }

    function modeHint(mode) {
        return win.tr("mode.hint." + mode);
    }

    function chargeTitle(profile) {
        return win.tr("charge." + profile);
    }

    function chargeHint(profile) {
        return win.tr("charge.hint." + profile);
    }

    function deviceInfoText() {
        if (!ctl.connected)
            return "";
        const colon = win.tr("system.colon");
        let lines = [
            win.tr("system.vendor") + colon + ctl.sysVendor,
            win.tr("system.model") + colon + ctl.sysProduct,
            win.tr("system.board") + colon + ctl.sysBoard,
            win.tr("system.bios") + colon + ctl.sysBiosVersion + " (" + ctl.sysBiosDate + ")",
            win.tr("system.ec") + colon + ctl.sysEcVersion
        ];
        if (ctl.sysSerial !== "")
            lines.push(win.tr("system.serial") + colon + ctl.sysSerial);
        if (ctl.connected)
            lines.push(win.trf("system.backend", win.backendText(ctl.backend)));
        return lines.join("\n");
    }

    // System tray
    property bool quitting: false

    function showWindow() {
        win.show();
        win.raise();
        win.requestActivate();
    }

    onClosing: close => {
        if (tray.available && !win.quitting && win.argValue("--screenshot") === "") {
            close.accepted = false;
            win.hide();
        }
    }

    // Status lines shared by tooltip and tray menu.
    readonly property string trayModeLine: ctl.connected ? win.trf("tray.mode", win.modeTitle(ctl.perfMode))
                                                         : win.tr("tray.no_daemon")
    readonly property string trayCpuLine: ctl.cpuTemp < 0 ? "" :
        "CPU: " + (ctl.cpuPower >= 0 ? ctl.cpuPower.toFixed(1) + " " + win.tr("unit.w") + " · " : "")
        + (ctl.cpuFreq > 0 ? (ctl.cpuFreq / 1000).toFixed(1) + " " + win.tr("unit.ghz") + " · " : "")
        + ctl.cpuTemp + " °C"
    readonly property string trayBatteryLine: {
        if (ctl.batteryCapacity < 0)
            return "";
        let s = win.trf("tray.battery", ctl.batteryCapacity);
        const p = ctl.batteryPower;
        if (Math.abs(p) >= 0.1)
            s += " · " + (p > 0 ? "+" : "−") + Math.abs(p).toFixed(1) + " " + win.tr("unit.w");
        if (win.chargeUpTo < 100)
            s += " · " + win.trf("tray.charge_up_to", win.chargeUpTo);
        else if (!win.hasChargeLimit && ctl.chargeProfile !== "" && ctl.chargeProfile !== "high_capacity")
            s += " · " + win.chargeTitle(ctl.chargeProfile).toLowerCase();
        return s;
    }

    Platform.SystemTrayIcon {
        id: tray
        visible: available
        icon.source: Qt.resolvedUrl("img/tray_" + (ctl.connected && ctl.perfMode ? ctl.perfMode : "unknown") + ".svg")
        tooltip: ["Open Revo", win.trayModeLine, win.trayCpuLine, win.trayBatteryLine]
                 .filter(l => l !== "").join("\n")

        onActivated: reason => {
            if (reason === Platform.SystemTrayIcon.Trigger) {
                if (win.visible)
                    win.hide();
                else
                    win.showWindow();
            }
        }

        menu: Platform.Menu {
            Platform.MenuItem {
                enabled: false
                text: win.trayModeLine
            }
            Platform.MenuItem {
                enabled: false
                visible: text !== ""
                text: win.trayCpuLine
            }
            Platform.MenuItem {
                enabled: false
                visible: text !== ""
                text: win.trayBatteryLine
            }
            Platform.MenuSeparator {}

            Platform.MenuItemGroup { id: trayModes }
            Platform.MenuItem {
                text: win.modeTitle("office"); checkable: true; group: trayModes
                checked: ctl.perfMode === "office"; enabled: win.canSwitchModes
                onTriggered: ctl.setPerf("office")
            }
            Platform.MenuItem {
                text: win.modeTitle("balanced"); checkable: true; group: trayModes
                checked: ctl.perfMode === "balanced"; enabled: win.canSwitchModes
                onTriggered: ctl.setPerf("balanced")
            }
            Platform.MenuItem {
                text: win.modeTitle("turbo"); checkable: true; group: trayModes
                checked: ctl.perfMode === "turbo"; enabled: win.canSwitchModes
                onTriggered: ctl.setPerf("turbo")
            }
            Platform.MenuSeparator {}
            Platform.MenuItem {
                text: win.tr("fanmax.title"); checkable: true
                visible: ctl.fanMax >= 0
                checked: ctl.fanMax === 1; enabled: ctl.connected
                onTriggered: ctl.requestFanMax(ctl.fanMax !== 1)
            }
            Platform.MenuItem {
                text: win.tr("tray.kbd"); checkable: true
                visible: ctl.kbdBrightness >= 0
                checked: ctl.kbdBrightness > 0; enabled: ctl.connected
                onTriggered: ctl.requestKbdBrightness(ctl.kbdBrightness > 0 ? 0
                                                      : (win.kbdOnLevel || Math.ceil(ctl.kbdMax / 2)))
            }
            Platform.MenuItem {
                text: "Fn Lock"; checkable: true
                visible: ctl.fnLock >= 0
                checked: ctl.fnLock === 1; enabled: ctl.connected
                onTriggered: ctl.requestFnLock(ctl.fnLock !== 1)
            }
            Platform.MenuItem {
                text: win.visible ? win.tr("tray.hide") : win.tr("tray.show")
                onTriggered: win.visible ? win.hide() : win.showWindow()
            }
            Platform.MenuItem {
                text: win.tr("tray.quit")
                onTriggered: {
                    win.quitting = true;
                    Qt.quit();
                }
            }
        }
    }

    // Debug capture with openrevo-gui --page N --screenshot file.png.
    function argValue(name) {
        const a = Qt.application.arguments;
        const i = a.indexOf(name);
        return i >= 0 && i + 1 < a.length ? a[i + 1] : "";
    }

    Timer {
        interval: 800
        running: win.argValue("--screenshot") !== ""
        onTriggered: {
            // Keep the block body. An expression-bodied arrow caused a crash during capture.
            body.grabToImage(r => {
                r.saveToFile(win.argValue("--screenshot"));
                Qt.quit();
            });
        }
    }

    Component.onCompleted: {
        Qt.uiLanguage = win.lang
        const page = win.argValue("--page");
        if (page !== "")
            nav.currentIndex = parseInt(page);
        // Without a tray the user could not reopen a hidden window.
        if (!win.visible && !tray.available)
            win.showWindow();
        ctl.listenInstances();
        ctl.listenEvents();
    }

    Timer {
        // AC changes trigger events. Poll power, frequency, temperature and fans.
        interval: win.visible ? 2000 : 5000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: ctl.refresh()
    }

    readonly property bool canSwitchModes: ctl.connected && ctl.profilesAvailable >= 3

    readonly property var modeColor: ({ office: "#38bdf8", balanced: "#34d399", turbo: "#fbbf24" })
    // Model measurements in watts, keyed by mode with sustained and burst values.
    readonly property var modeLimits: JSON.parse(ctl.modeLimits || "{}")

    readonly property var chargeColor: ({
        high_capacity: "#fbbf24", balanced: "#34d399", stationary: "#38bdf8"
    })
    // Charge targets on boards supporting percentage limits.
    readonly property var chargeLimitOf: ({ high_capacity: 100, balanced: 80, stationary: 60 })
    readonly property bool hasChargeLimit: ctl.chargeLimit >= 0
    // Current effective charge target.
    readonly property int chargeUpTo: win.hasChargeLimit && ctl.chargeLimitActive
                                      && ctl.chargeLimit > 0 && ctl.chargeLimit < 100 ? ctl.chargeLimit : 100

    // Restore the last nonzero brightness.
    property int kbdOnLevel: 0
    Connections {
        target: ctl
        function onKbdBrightnessChanged() {
            if (ctl.kbdBrightness > 0)
                win.kbdOnLevel = ctl.kbdBrightness;
        }
    }
    readonly property var kbdColors: [
        { key: "white", c: "#ffffff" }, { key: "red", c: "#ff0000" },
        { key: "orange", c: "#ff6000" }, { key: "yellow", c: "#ffc800" },
        { key: "green", c: "#00ff00" }, { key: "cyan", c: "#00ffff" },
        { key: "blue", c: "#0000ff" }, { key: "purple", c: "#a000ff" }
    ]

    // Format 16800 as 16.8 V.
    function volts(mv) {
        const value = (mv / 1000).toFixed(1);
        return (win.lang === "ru" ? value.replace(".", ",") : value) + " " + win.tr("unit.volt");
    }

    readonly property var pages: ["perf", "battery", "keys", "system", "about"]

    header: ToolBar {
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12

            Label {
                text: "Open Revo"
                font.pixelSize: 18
                font.bold: true
            }
            Item { Layout.fillWidth: true }
            Rectangle {
                width: 10
                height: 10
                radius: 5
                color: ctl.connected ? "#3cb371" : "#d9534f"
            }
            Label {
                text: ctl.connected ? win.backendText(ctl.backend) : win.tr("app.no_daemon")
                elide: Text.ElideRight
                Layout.maximumWidth: 320
            }
        }
    }

    Pane {
        id: body
        anchors.fill: parent
        padding: 0

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            // Warnings
            Pane {
                Layout.fillWidth: true
                visible: warning.text.length > 0
                background: Rectangle { color: "#fff3cd" }

                Label {
                    id: warning
                    textFormat: Text.PlainText
                    width: parent.width
                    wrapMode: Text.Wrap
                    color: "#664d03"
                    text: {
                        if (!ctl.connected)
                            return win.localize(ctl.errorText) + "\n" + win.tr("warn.daemon_down");
                        let s = win.localize(ctl.actionError);
                        if (ctl.errorText)
                            s = (s ? s + "\n" : "") + win.localize(ctl.errorText);
                        if (!ctl.isMechrevo && !ctl.backend.startsWith("mock"))
                            s = (s ? s + "\n" : "") + win.tr("warn.unsupported_model");
                        return s;
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                // Sidebar navigation.
                Rectangle {
                    Layout.preferredWidth: 232
                    Layout.fillHeight: true
                    color: Qt.darker(win.palette.window, 1.04)

                    ListView {
                        id: nav
                        anchors.fill: parent
                        anchors.margins: 8
                        spacing: 2
                        model: win.pages
                        currentIndex: 0
                        focus: true
                        keyNavigationEnabled: true
                        boundsBehavior: Flickable.StopAtBounds

                        delegate: ItemDelegate {
                            id: navItem
                            required property var modelData
                            required property int index
                            readonly property bool current: ListView.isCurrentItem
                            width: ListView.view.width
                            height: 42
                            leftPadding: 12
                            onClicked: nav.currentIndex = index

                            background: Rectangle {
                                radius: 8
                                color: navItem.current ? Qt.rgba(0.18, 0.5, 0.76, 0.14)
                                     : navItem.hovered ? Qt.rgba(0.5, 0.5, 0.5, 0.12)
                                     : "transparent"
                                Behavior on color { ColorAnimation { duration: 120 } }

                                // Selection indicator.
                                Rectangle {
                                    visible: navItem.current
                                    width: 3
                                    height: 20
                                    radius: 1.5
                                    anchors.left: parent.left
                                    anchors.leftMargin: 2
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: "#2f7fc1"
                                }
                            }

                            contentItem: RowLayout {
                                spacing: 12
                                Image {
                                    source: "img/nav_" + navItem.modelData + (navItem.current ? "_on" : "") + ".svg"
                                    sourceSize: Qt.size(20, 20)
                                    Layout.preferredWidth: 20
                                    Layout.preferredHeight: 20
                                }
                                Label {
                                    Layout.fillWidth: true
                                    text: win.tr("nav." + navItem.modelData)
                                    font.pixelSize: 14
                                    font.weight: navItem.current ? Font.DemiBold : Font.Normal
                                    color: navItem.current ? "#2f7fc1" : win.palette.windowText
                                    elide: Text.ElideRight
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    color: Qt.darker(win.palette.window, 1.15)
                }

                StackLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.margins: 16
                    currentIndex: nav.currentIndex

                    // Performance
                    ScrollView {
                        id: perfScroll
                        clip: true
                        contentWidth: availableWidth

                    ColumnLayout {
                        width: perfScroll.availableWidth
                        spacing: 14

                        Label {
                            text: win.tr("nav.perf")
                            font.pixelSize: 16
                            font.bold: true
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 10

                            Repeater {
                                model: ["office", "balanced", "turbo"]

                                ModeTile {
                                    required property string modelData
                                    readonly property string mode: modelData
                                    readonly property var limits: win.modeLimits[mode]
                                    Layout.fillWidth: true
                                    Layout.preferredWidth: 1
                                    imageSize: 64
                                    image: "img/mode_" + mode + ".svg"
                                    caption: win.modeTitle(mode)
                                    subtitle: limits ? win.trf("mode.watts", limits[0]) : ""
                                    accent: win.modeColor[mode]
                                    checked: ctl.perfMode === mode
                                    enabled: win.canSwitchModes
                                    ToolTip.visible: hovered
                                    ToolTip.delay: 400
                                    ToolTip.text: win.modeHint(mode) + (limits
                                        ? (ctl.acOnline === 0
                                           ? win.trf("mode.limits_battery", limits[0], limits[1])
                                           : win.trf("mode.limits_ac", limits[0], limits[1]))
                                        : "")
                                    // Wait for the daemon before changing the selection.
                                    onClicked: {
                                        checked = Qt.binding(() => ctl.perfMode === mode);
                                        ctl.setPerf(mode);
                                    }
                                }
                            }
                        }

                        Label {
                            visible: ctl.connected && ctl.perfRaw >= 0 && ctl.perfMode === ""
                            text: win.trf("perf.unknown_mode", ctl.perfRaw.toString(16).padStart(2, "0"))
                        }

                        // Live readings.
                        Rectangle {
                            Layout.fillWidth: true
                            implicitHeight: nowCol.implicitHeight + 28
                            radius: 12
                            color: "#1f1f1f"
                            visible: ctl.cpuTemp >= 0 || ctl.cpuPower >= 0

                            ColumnLayout {
                                id: nowCol
                                anchors.fill: parent
                                anchors.margins: 14
                                spacing: 12

                                Row {
                                    id: metrics
                                    Layout.fillWidth: true

                                    Repeater {
                                        model: [
                                            { v: ctl.cpuPower >= 0 ? ctl.cpuPower.toFixed(1) : "—",
                                              u: win.tr("unit.w"), l: win.tr("perf.cpu_power") },
                                            { v: ctl.cpuFreq > 0 ? (ctl.cpuFreq / 1000).toFixed(2) : "—",
                                              u: win.tr("unit.ghz"), l: win.tr("perf.frequency") },
                                            { v: ctl.cpuTemp >= 0 ? ctl.cpuTemp : "—",
                                              u: "°C", l: win.tr("perf.temperature"),
                                              hot: ctl.cpuTemp >= 95 }
                                        ]
                                        Column {
                                            required property var modelData
                                            width: metrics.width / 3
                                            Label {
                                                anchors.horizontalCenter: parent.horizontalCenter
                                                textFormat: Text.StyledText
                                                text: "<b>" + modelData.v + "</b> <small>" + modelData.u + "</small>"
                                                color: modelData.hot ? "#f43f5e" : "white"
                                                font.pixelSize: 24
                                            }
                                            Label {
                                                anchors.horizontalCenter: parent.horizontalCenter
                                                text: modelData.l
                                                color: "#8a8a8a"
                                                font.pixelSize: 11
                                            }
                                        }
                                    }
                                }

                                // Fans.
                                RowLayout {
                                    Layout.fillWidth: true
                                    visible: ctl.fan1 >= 0
                                    spacing: 16

                                    // A numeric model keeps rows alive during refresh so the bars do not
                                    // animate from zero every time.
                                    Repeater {
                                        model: 2
                                        RowLayout {
                                            id: fanRow
                                            required property int index
                                            readonly property int v: index === 0 ? ctl.fan1 : ctl.fan2
                                            readonly property string n: index === 0 ? "CPU" : win.tr("perf.fan_second")
                                            Layout.fillWidth: true
                                            visible: v >= 0
                                            spacing: 8

                                            Image {
                                                source: "img/fan.svg"
                                                sourceSize: Qt.size(22, 22)
                                                // Spin while the fan is running.
                                                RotationAnimation on rotation {
                                                    from: 0; to: 360
                                                    duration: Math.max(300, 3000 - fanRow.v * 25)
                                                    loops: Animation.Infinite
                                                    running: fanRow.v > 0 && win.visible
                                                }
                                            }
                                            Label {
                                                text: win.trf("perf.fan", fanRow.n)
                                                color: "#8a8a8a"
                                                font.pixelSize: 12
                                            }
                                            Rectangle {
                                                Layout.fillWidth: true
                                                height: 6
                                                radius: 3
                                                color: "#333333"
                                                Rectangle {
                                                    width: parent.width * fanRow.v / 100
                                                    height: parent.height
                                                    radius: 3
                                                    color: win.modeColor[ctl.perfMode] || "#9ca3af"
                                                    Behavior on width { NumberAnimation { duration: 300 } }
                                                }
                                            }
                                            Label {
                                                Layout.preferredWidth: 38
                                                horizontalAlignment: Text.AlignRight
                                                text: fanRow.v > 0 ? fanRow.v + "%" : win.tr("perf.fan_stopped")
                                                color: "white"
                                                font.pixelSize: 12
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: ctl.fanMax >= 0
                            spacing: 10

                            Switch {
                                enabled: ctl.connected
                                checked: ctl.fanMax === 1
                                onToggled: {
                                    const want = checked;
                                    checked = Qt.binding(() => ctl.fanMax === 1);
                                    ctl.requestFanMax(want);
                                }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0
                                Label {
                                    text: win.tr("fanmax.title")
                                    font.bold: true
                                }
                                Label {
                                    Layout.fillWidth: true
                                    wrapMode: Text.Wrap
                                    opacity: 0.65
                                    font.pixelSize: 12
                                    text: ctl.fanMax === 1
                                        ? win.tr("fanmax.on")
                                        : win.tr("fanmax.off")
                                }
                            }
                        }

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            opacity: 0.6
                            font.pixelSize: 12
                            visible: Object.keys(win.modeLimits).length > 0
                            text: (ctl.acOnline === 0
                                ? win.tr("perf.measured_battery")
                                : win.tr("perf.measured_ac"))
                                + win.tr("perf.measured_suffix")
                        }
                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            opacity: 0.6
                            font.pixelSize: 12
                            text: win.tr("perf.cli_hint")
                        }
                        Item { Layout.fillHeight: true }
                    }
                    }

                    // Battery
                    ScrollView {
                        id: batScroll
                        clip: true
                        contentWidth: availableWidth

                    ColumnLayout {
                        id: batPage
                        width: batScroll.availableWidth
                        spacing: 14

                        function hm(hours) {
                            if (!isFinite(hours) || hours <= 0 || hours > 48)
                                return "";
                            const h = Math.floor(hours), m = Math.round((hours - h) * 60);
                            return h > 0 ? win.trf("duration.hm", h, m) : win.trf("duration.m", m);
                        }

                        Label {
                            text: win.tr("nav.battery")
                            font.pixelSize: 16
                            font.bold: true
                        }

                        // Battery status.
                        Rectangle {
                            Layout.fillWidth: true
                            implicitHeight: card.implicitHeight + 32
                            radius: 12
                            color: "#1f1f1f"

                            ColumnLayout {
                                id: card
                                anchors.fill: parent
                                anchors.margins: 16
                                spacing: 10

                                RowLayout {
                                    spacing: 16

                                    Label {
                                        text: ctl.batteryCapacity >= 0 ? ctl.batteryCapacity + "%" : "—"
                                        color: "white"
                                        font.pixelSize: 40
                                        font.bold: true
                                    }
                                    ColumnLayout {
                                        spacing: 2
                                        Label {
                                            color: "white"
                                            font.pixelSize: 15
                                            text: {
                                                const st = { "Charging": win.tr("batt.state.charging"),
                                                             "Discharging": win.tr("batt.state.discharging"),
                                                             "Not charging": win.tr("batt.state.not_charging"),
                                                             "Full": win.tr("batt.state.full") };
                                                // Explain when the charge limit stopped charging.
                                                if (ctl.batteryStatus === "Not charging" && ctl.acOnline === 1
                                                        && win.chargeUpTo < 100 && ctl.batteryCapacity >= win.chargeUpTo - 2)
                                                    return win.trf("batt.held_at", win.chargeUpTo);
                                                return st[ctl.batteryStatus] || ctl.batteryStatus || "—";
                                            }
                                        }
                                        Label {
                                            color: "#bbbbbb"
                                            text: {
                                                const p = ctl.batteryPower;
                                                let s = ctl.acOnline === 1 ? win.tr("batt.on_ac") : win.tr("batt.on_battery");
                                                if (Math.abs(p) >= 0.1)
                                                    s += " · " + (p > 0 ? "+" : "−") + Math.abs(p).toFixed(1) + " " + win.tr("unit.w");
                                                const e = ctl.batteryEnergy, f = ctl.batteryEnergyFull;
                                                if (p < -0.5 && e > 0)
                                                    s += " · " + win.trf("batt.remaining", batPage.hm(e / -p));
                                                else if (p > 0.5 && e > 0 && f > 0) {
                                                    const t = batPage.hm((f - e) / p);
                                                    if (t) s += " · " + win.trf("batt.until_full", t);
                                                }
                                                return s;
                                            }
                                        }
                                    }
                                }

                                // Charge level.
                                Item {
                                    Layout.fillWidth: true
                                    implicitHeight: 26

                                    Rectangle {
                                        id: bar
                                        width: parent.width - 8
                                        height: 26
                                        radius: 6
                                        color: "#333333"
                                        clip: true

                                        Rectangle {
                                            width: parent.width * Math.max(0, ctl.batteryCapacity) / 100
                                            height: parent.height
                                            radius: 6
                                            color: ctl.batteryStatus === "Charging" ? "#ff6900"
                                                 : ctl.batteryCapacity <= 15 ? "#d9534f" : "#3cb371"
                                            Behavior on width { NumberAnimation { duration: 300 } }
                                        }
                                    }
                                    // Battery terminal.
                                    Rectangle {
                                        x: bar.width + 2; y: 7
                                        width: 5; height: 12; radius: 2
                                        color: "#333333"
                                    }
                                }

                                Label {
                                    color: "#999999"
                                    font.pixelSize: 12
                                    visible: text.length > 0
                                    text: {
                                        let s = [];
                                        const e = ctl.batteryEnergy, f = ctl.batteryEnergyFull, d = ctl.batteryEnergyDesign;
                                        if (e > 0 && f > 0)
                                            s.push(win.trf("batt.energy_of", e.toFixed(1), f.toFixed(1)));
                                        if (f > 0 && d > 0)
                                            s.push(win.trf("batt.design_capacity", Math.round(f / d * 100), d.toFixed(0)));
                                        return s.join(" · ");
                                    }
                                }

                                // The daemon reads cycles and charge voltage from EC memory.
                                Label {
                                    id: voltageLine
                                    color: "#999999"
                                    font.pixelSize: 12
                                    visible: text.length > 0
                                    readonly property string volts: ctl.chargeVoltageMv > 0
                                        ? win.trf("batt.ec_charges_to", win.volts(ctl.chargeVoltageMv),
                                                  win.volts(ctl.fullVoltageMv)) : ""
                                    text: {
                                        let s = [];
                                        if (ctl.batteryCycles >= 0)
                                            s.push(win.trf("batt.cycles", ctl.batteryCycles));
                                        if (volts !== "")
                                            s.push(volts);
                                        return s.join(" · ");
                                    }
                                    MouseArea {
                                        id: voltageArea
                                        anchors.fill: parent
                                        hoverEnabled: true
                                    }
                                    ToolTip.visible: voltageArea.containsMouse && ctl.chargeVoltageMv > 0
                                    ToolTip.delay: 300
                                    ToolTip.text: win.trf("batt.voltage_tip", win.volts(ctl.fullVoltageMv))
                                }
                                Label {
                                    Layout.fillWidth: true
                                    wrapMode: Text.Wrap
                                    color: "#999999"
                                    font.pixelSize: 12
                                    visible: ctl.voltageDerating > 0
                                    text: win.trf("batt.derating",
                                                  win.volts(ctl.fullVoltageMv - ctl.chargeVoltageMv))
                                }
                            }
                        }

                        Label {
                            text: win.tr("batt.profile_title")
                            font.pixelSize: 15
                            font.bold: true
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 10

                            Repeater {
                                model: ["high_capacity", "balanced", "stationary"]

                                ModeTile {
                                    required property string modelData
                                    readonly property string profile: modelData
                                    Layout.fillWidth: true
                                    Layout.preferredWidth: 1
                                    imageSize: 64
                                    image: "img/charge_" + profile + ".svg"
                                    caption: win.chargeTitle(profile)
                                    subtitle: win.hasChargeLimit ? win.trf("batt.upto", win.chargeLimitOf[profile]) : ""
                                    accent: win.chargeColor[profile]
                                    checked: ctl.chargeProfile === profile
                                    enabled: ctl.connected && (ctl.chargeProfile !== "" || win.hasChargeLimit)
                                    ToolTip.visible: hovered
                                    ToolTip.delay: 400
                                    ToolTip.text: win.chargeHint(profile)
                                    onClicked: {
                                        checked = Qt.binding(() => ctl.chargeProfile === profile);
                                        ctl.setCharge(profile);
                                    }
                                }
                            }
                        }

                        Label {
                            Layout.fillWidth: true
                            visible: win.hasChargeLimit && ctl.connected && ctl.chargeProfile === ""
                            wrapMode: Text.Wrap
                            text: win.trf("batt.custom_limit", win.chargeUpTo)
                        }

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            opacity: 0.7
                            visible: win.hasChargeLimit
                            text: win.tr("batt.limit_tip")
                        }

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            opacity: 0.7
                            visible: ctl.connected && !win.hasChargeLimit && ctl.chargeProfile !== ""
                            text: win.tr("batt.fw_note")
                        }
                        Item { Layout.fillHeight: true }
                    }
                    }

                    // Keyboard
                    ColumnLayout {
                        spacing: 12

                        Label {
                            text: win.tr("nav.keys")
                            font.pixelSize: 16
                            font.bold: true
                        }

                        // Backlight
                        RowLayout {
                            Layout.fillWidth: true
                            visible: ctl.kbdBrightness >= 0
                            spacing: 10

                            Switch {
                                enabled: ctl.connected
                                checked: ctl.kbdBrightness > 0
                                onToggled: {
                                    const want = checked;
                                    checked = Qt.binding(() => ctl.kbdBrightness > 0);
                                    ctl.requestKbdBrightness(want ? (win.kbdOnLevel || Math.ceil(ctl.kbdMax / 2)) : 0);
                                }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0
                                Label {
                                    text: win.tr("kbd.backlight")
                                    font.bold: true
                                }
                                Label {
                                    Layout.fillWidth: true
                                    wrapMode: Text.Wrap
                                    opacity: 0.65
                                    font.pixelSize: 12
                                    text: win.tr("kbd.hint")
                                }
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            Layout.leftMargin: 4
                            visible: ctl.kbdBrightness >= 0 && ctl.kbdMax > 1
                            spacing: 6

                            Label {
                                text: win.tr("kbd.brightness")
                                Layout.preferredWidth: 70
                            }
                            Repeater {
                                model: ctl.kbdMax
                                Button {
                                    required property int index
                                    readonly property int level: index + 1
                                    Layout.preferredWidth: 44
                                    text: level
                                    checkable: true
                                    checked: ctl.kbdBrightness === level
                                    enabled: ctl.connected
                                    onClicked: {
                                        checked = Qt.binding(() => ctl.kbdBrightness === level);
                                        ctl.requestKbdBrightness(level);
                                    }
                                }
                            }
                            Item { Layout.fillWidth: true }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            Layout.leftMargin: 4
                            visible: ctl.kbdBrightness >= 0 && ctl.kbdColor !== ""
                            spacing: 8

                            Label {
                                text: win.tr("kbd.color")
                                Layout.preferredWidth: 70
                            }
                            Repeater {
                                model: win.kbdColors
                                Rectangle {
                                    id: swatch
                                    required property var modelData
                                    readonly property bool current: Qt.colorEqual(ctl.kbdColor, modelData.c)
                                    width: 28
                                    height: 28
                                    radius: 14
                                    color: modelData.c
                                    border.width: current ? 3 : 1
                                    border.color: current ? "#2f7fc1" : Qt.darker(win.palette.window, 1.4)
                                    opacity: ctl.connected ? 1 : 0.4

                                    MouseArea {
                                        id: swatchArea
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        enabled: ctl.connected
                                        onClicked: ctl.requestKbdColor(swatch.modelData.c)
                                    }
                                    ToolTip.visible: swatchArea.containsMouse
                                    ToolTip.delay: 400
                                    ToolTip.text: win.tr("kbd.color." + swatch.modelData.key)
                                }
                            }
                            Item { Layout.fillWidth: true }
                        }

                        Item { implicitHeight: 4; visible: ctl.kbdBrightness >= 0 }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 10

                            Switch {
                                enabled: ctl.connected && ctl.fnLock >= 0
                                checked: ctl.fnLock === 1
                                onToggled: {
                                    const want = checked;
                                    checked = Qt.binding(() => ctl.fnLock === 1);
                                    ctl.requestFnLock(want);
                                }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0
                                Label {
                                    text: ctl.fnLock < 0 ? win.tr("kbd.fn_unsupported") : "Fn Lock"
                                    font.bold: true
                                }
                                Label {
                                    Layout.fillWidth: true
                                    wrapMode: Text.Wrap
                                    opacity: 0.65
                                    font.pixelSize: 12
                                    text: ctl.fnLock === 1
                                        ? win.tr("kbd.fn_on")
                                        : win.tr("kbd.fn_off")
                                }
                            }
                        }

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            opacity: 0.7
                            text: win.tr("kbd.cli_hint")
                        }
                        Item { Layout.fillHeight: true }
                    }

                    // System
                    ScrollView {
                        id: sysScroll
                        clip: true
                        contentWidth: availableWidth

                        ColumnLayout {
                            width: sysScroll.availableWidth
                            spacing: 8

                            Label {
                                text: win.tr("system.power")
                                font.pixelSize: 16
                                font.bold: true
                                visible: ctl.usbPowershare >= 0 || ctl.acAutoBoot >= 0
                            }

                            Repeater {
                                model: [
                                    { key: "usb" },
                                    { key: "boot" }
                                ]
                                RowLayout {
                                    id: powerRow
                                    required property var modelData
                                    readonly property int value: modelData.key === "usb" ? ctl.usbPowershare : ctl.acAutoBoot
                                    Layout.fillWidth: true
                                    visible: value >= 0
                                    spacing: 10

                                    Switch {
                                        enabled: ctl.connected
                                        checked: powerRow.value === 1
                                        onToggled: {
                                            const want = checked;
                                            checked = Qt.binding(() => powerRow.value === 1);
                                            if (powerRow.modelData.key === "usb")
                                                ctl.requestUsbPowershare(want);
                                            else
                                                ctl.requestAcAutoBoot(want);
                                        }
                                    }
                                    ColumnLayout {
                                        Layout.fillWidth: true
                                        spacing: 0
                                        Label {
                                            text: win.tr("system." + powerRow.modelData.key + "_title")
                                            font.bold: true
                                        }
                                        Label {
                                            Layout.fillWidth: true
                                            wrapMode: Text.Wrap
                                            opacity: 0.65
                                            font.pixelSize: 12
                                            text: win.tr("system." + powerRow.modelData.key + "_hint")
                                        }
                                    }
                                }
                            }

                            Item { implicitHeight: 8; visible: ctl.usbPowershare >= 0 || ctl.acAutoBoot >= 0 }

                            // Language selector above system information.
                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 10

                                Label {
                                    text: win.tr("system.language")
                                    font.bold: true
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                }
                                ComboBox {
                                    id: languageBox
                                    Layout.preferredWidth: 170
                                    model: languages
                                    textRole: "name"
                                    currentIndex: {
                                        for (let i = 0; i < languages.count; ++i) {
                                            if (languages.get(i).code === ctl.language)
                                                return i;
                                        }
                                        return 0;
                                    }
                                    onActivated: index => ctl.changeLanguage(languages.get(index).code)
                                }
                            }
                            Label {
                                Layout.fillWidth: true
                                wrapMode: Text.Wrap
                                opacity: 0.65
                                font.pixelSize: 12
                                text: win.tr(ctl.settingsFailed ? "settings.failed" : "system.language_hint")
                            }

                            Label {
                                text: win.tr("system.info")
                                font.pixelSize: 16
                                font.bold: true
                            }
                            TextArea {
                                Layout.fillWidth: true
                                readOnly: true
                                selectByMouse: true
                                wrapMode: Text.Wrap
                                text: win.deviceInfoText()
                            }
                            Item { Layout.fillHeight: true }
                        }
                    }

                    // About
                    ScrollView {
                        id: aboutView
                        clip: true
                        contentWidth: availableWidth

                        Label {
                            width: aboutView.availableWidth
                            wrapMode: Text.Wrap
                            textFormat: Text.MarkdownText
                            onLinkActivated: link => Qt.openUrlExternally(link)
                            text: win.tr("about.text")
                        }
                    }
                }
            }
        }
    }
}
