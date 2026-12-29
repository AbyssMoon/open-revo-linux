#!/usr/bin/env python3
"""Проверка каталогов Qt Linguist без установки Qt."""
from pathlib import Path
import re
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1] / "crates"
GUI = ROOT / "openrevo-gui"


def catalog(lang):
    path = GUI / "i18n" / f"qml_{lang}.ts"
    result = {}
    for context in ET.parse(path).findall("context"):
        if context.findtext("name"):
            raise ValueError(f"{path}: для qsTrId нужно пустое имя контекста")
        for message in context.findall("message"):
            key = message.attrib["id"]
            source = message.findtext("source")
            value = message.findtext("translation")
            if not value or message.find("translation").get("type") or key in result:
                raise ValueError(f"{path}: отсутствует или повторяется перевод {key}")
            if sorted(re.findall(r"%[1-9]\d*", source)) != sorted(re.findall(r"%[1-9]\d*", value)):
                raise ValueError(f"{path}: параметры {key} отличаются")
            result[key] = source
    return result


ru = catalog("ru")
for language in ("en", "zh"):
    other = catalog(language)
    if other != ru:
        raise ValueError(f"{language}: отличаются ключи или исходные строки {other.items() ^ ru.items()}")

qml = (GUI / "qml/Main.qml").read_text()
used = set(re.findall(r'win\.trf?\("([^"]+)"\s*[,)]', qml))
for path in ROOT.glob("*/src/*.rs"):
    used.update(re.findall(r'"(err\.[\w.]+)"', path.read_text()))
if used - ru.keys():
    raise ValueError(f"Нет перевода для {used - ru.keys()}")
print(f"Проверено {len(ru)} строк в каждом из трёх каталогов")
