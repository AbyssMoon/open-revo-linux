# Как помочь проекту

## Проверить свою модель

Больше всего проекту нужны данные с других ноутбуков MECHREVO и TongFang. Проверка
только читает состояние и ничего не меняет — команды в README, раздел
[«Проверка своей модели»](README.ru.md#проверка-своей-модели).

Если модули не загружаются (`Key was rejected by service` / `Required key not available`),
у вас включён Secure Boot: подпишите их своим ключом MOK или проверьте с выключенным
Secure Boot.

Откройте issue «Модель: …» и приложите:

- вывод `sudo openrevo probe`;
- `cat /sys/class/dmi/id/{sys_vendor,product_name,board_name,bios_version,ec_firmware_release}`;
- какие режимы и с какой мощностью в фирменном ControlCenter (если знаете) и что работает
  в `./run.sh`.

Замеры режимов очень помогают: `stress-ng --cpu $(nproc) --timeout 120s` в каждом режиме
и мощность CPU из окна программы через минуту нагрузки — от сети и от батареи.

## Сообщить об ошибке

Укажите модель и плату (`cat /sys/class/dmi/id/{product_name,board_name}`), дистрибутив,
ядро (`uname -r`), окружение рабочего стола и лог демона (`journalctl -u openrevod`,
`state/daemon.log` в переносной сборке или `build/daemon.log` у отладочного демона).

## Код

- Как собрать, запустить без железа и отлаживать на ноутбуке — [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md);
  регистры и замеры — [docs/HARDWARE.md](docs/HARDWARE.md).
- Комментарии, сообщения CLI и логи пишите на английском. Для GUI обновляйте все три каталога Qt Linguist (см. docs/DEVELOPMENT.md). Комментарий объясняет *почему*
  (особенность прошивки или драйвера), а не пересказывает код.
- Каждое значение прошивки — с источником: исходник tuxedo-drivers, вызов на железе или
  замер. Не проверенное на железе помечайте в HARDWARE.md.
- Перед коммитом: `cargo build --workspace && cargo test --workspace`; изменения
  в `backend.rs`, демоне и драйвере проверьте на ноутбуке — эмуляция их не покрывает.
- Значения и замеры, снятые на одной модели, показывайте только для неё (через `SysInfo`).
- `third_party/tuxedo-drivers/src` руками не правьте: патч в `patches/`, затем
  `scripts/update-driver.sh`.

## Лицензия

Присылая изменения, вы соглашаетесь распространять их под GNU GPL v3 или новее
(патчи к драйверу — под GNU GPL v2, как сам tuxedo-drivers).
