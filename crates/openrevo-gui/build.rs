use cxx_qt_build::{CxxQtBuilder, QmlModule};
use qt_build_utils::QResourceFile;
use std::{env, path::PathBuf, process::Command};

fn translations() -> Vec<QResourceFile> {
    println!("cargo:rerun-if-env-changed=LRELEASE");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let tool = env::var_os("LRELEASE").map(PathBuf::from).unwrap_or_else(|| {
        let qmake = env::var_os("QMAKE").unwrap_or_else(|| "qmake6".into());
        if let Ok(query) = Command::new(qmake).args(["-query", "QT_HOST_BINS"]).output() {
            let path = PathBuf::from(String::from_utf8_lossy(&query.stdout).trim()).join("lrelease");
            if path.is_file() {
                return path;
            }
        }
        "lrelease".into()
    });
    ["ru", "en", "zh"]
        .into_iter()
        .map(|lang| {
            let source = format!("i18n/qml_{lang}.ts");
            let name = format!("qml_{lang}.qm");
            let dest = out.join(&name);
            println!("cargo:rerun-if-changed={source}");
            let status = Command::new(&tool)
                .args(["-idbased", &source, "-qm"])
                .arg(&dest)
                .status()
                .expect("Нужен Qt 6 Linguist (lrelease), укажите LRELEASE");
            assert!(status.success(), "lrelease: {source}");
            // cxx-qt отслеживает и сами .qm как входные файлы. С меткой времени
            // запуска lrelease Cargo каждый раз повторно запускал бы build.rs.
            let modified = std::fs::metadata(&source).unwrap().modified().unwrap();
            std::fs::File::open(&dest).unwrap().set_modified(modified).unwrap();
            QResourceFile::new(dest).alias(format!("qml/i18n/{name}"))
        })
        .collect()
}

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("org.openrevo").qml_files(["qml/Main.qml", "qml/ModeTile.qml"]))
        .qt_module("Gui")
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .qrc_resources([
            "qml/img/mode_office.svg",
            "qml/img/mode_balanced.svg",
            "qml/img/mode_turbo.svg",
            "qml/img/tray_office.svg",
            "qml/img/tray_balanced.svg",
            "qml/img/tray_turbo.svg",
            "qml/img/tray_unknown.svg",
            "qml/img/charge_high_capacity.svg",
            "qml/img/charge_balanced.svg",
            "qml/img/charge_stationary.svg",
            "qml/img/fan.svg",
            "qml/img/nav_perf.svg",
            "qml/img/nav_perf_on.svg",
            "qml/img/nav_battery.svg",
            "qml/img/nav_battery_on.svg",
            "qml/img/nav_keys.svg",
            "qml/img/nav_keys_on.svg",
            "qml/img/nav_system.svg",
            "qml/img/nav_system_on.svg",
            "qml/img/nav_about.svg",
            "qml/img/nav_about_on.svg",
        ])
        .qrc_resources(translations())
        .files(["src/controller.rs"])
        .build();
}
