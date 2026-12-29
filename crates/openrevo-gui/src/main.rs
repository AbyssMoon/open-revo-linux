//! Open Revo desktop app (Qt 6 / QML).

mod controller;
mod single_instance;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    // Allow captures while the regular GUI is running.
    if !has("--screenshot") {
        if let single_instance::Instance::Secondary = single_instance::acquire(!has("--tray")) {
            return;
        }
    }

    // Fusion is the only style bundled with the portable build.
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Fusion");
    }
    // KDE's KStatusNotifierItem creates a QMenu, which aborts without QApplication. The portal theme can
    // also load KDE on system Qt. The generic theme uses Qt's own QDBusTrayIcon with the same
    // StatusNotifierItem protocol and no widgets.
    std::env::set_var("QT_QPA_PLATFORMTHEME", "generic");

    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/openrevo/qml/Main.qml"));
    }

    if let Some(app) = app.as_mut() {
        app.exec();
    }
    single_instance::release();
}
