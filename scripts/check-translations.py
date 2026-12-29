#!/usr/bin/env python3
"""Check Qt Linguist catalogs without installing Qt."""
from pathlib import Path
import re
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1] / "crates"
GUI = ROOT / "openrevo-gui"


def catalog(lang):
    path = GUI / "i18n" / f"qml_{lang}.ts"
    result = {}
    root = ET.parse(path).getroot()
    if root.get("sourcelanguage") != "en" or root.get("language") != lang:
        raise ValueError(f"{path}: incorrect source or target language")
    for context in root.findall("context"):
        if context.findtext("name"):
            raise ValueError(f"{path}: qsTrId requires an empty context name")
        for message in context.findall("message"):
            key = message.attrib["id"]
            source = message.findtext("source")
            value = message.findtext("translation")
            if not value or message.find("translation").get("type") or key in result:
                raise ValueError(f"{path}: missing or duplicate translation for {key}")
            if sorted(re.findall(r"%[1-9]\d*", source)) != sorted(re.findall(r"%[1-9]\d*", value)):
                raise ValueError(f"{path}: placeholder mismatch for {key}")
            if lang == "en" and source != value:
                raise ValueError(f"{path}: English source and translation differ for {key}")
            result[key] = source
    return result


en = catalog("en")
for language in ("ru", "zh"):
    other = catalog(language)
    if other != en:
        raise ValueError(f"{language}: keys or source strings differ {other.items() ^ en.items()}")

qml = (GUI / "qml/Main.qml").read_text()
used = set(re.findall(r'win\.trf?\("([^"]+)"\s*[,)]', qml))
used.update(re.findall(r'qsTrId\("([^"]+)"\)', qml))
for path in ROOT.glob("*/src/*.rs"):
    used.update(re.findall(r'"(err\.[\w.]+)"', path.read_text()))
if used - en.keys():
    raise ValueError(f"Missing translations for {used - en.keys()}")
print(f"Checked {len(en)} strings in each of the three catalogs")
