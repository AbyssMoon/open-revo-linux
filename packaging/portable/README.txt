Open Revo — переносная сборка
==============================

Режимы производительности и профиль заряда ноутбуков MECHREVO (Uniwill /
TongFang) без установки в систему. Qt 6 встроен.

1. Собрать драйвер под своё ядро (один раз после каждого обновления ядра).
   Нужны заголовки ядра и компилятор:
     Fedora:  sudo dnf install kernel-devel gcc make
     Ubuntu:  sudo apt install linux-headers-$(uname -r) build-essential

     ./build-driver.sh

   Если запрошен gcc-15, установите этот компилятор и повторите сборку.
   Системный GCC менять не нужно.

2. Проверить, что драйвер видит ноутбук (только чтение):

     ./run.sh probe

   3 означает, что драйвер разрешил выбор режима. 0 — выбор недоступен.
   На MECHREVO WUJIE 15X (WUJIE15-GX5HRXG) и 15X PRO (WUJIE Series-X5SP4NAG)
   все три режима доступны независимо от версии BIOS и EC. На 15X PRO замеры
   мощности от сети и от батареи сделаны на BIOS N.1.10MRO07 с EC 1.3.
   На KUANGSHI (X6xx57TW, BIOS N.1.15MRO07) доступны все три режима
   и штатные профили заряда high_capacity, balanced и stationary.
   На 15X PRO и KUANGSHI лимит заряда в процентах недоступен.

3. Запуск: демон от root (sudo) + окно; выход — через меню в трее.

     ./run.sh

   Без ноутбука MECHREVO — эмуляция, root не нужен:

     ./run.sh --mock

С включённым Secure Boot самосборные модули не загрузятся («Key was rejected
by service»): поставьте пакет (.rpm/.deb — DKMS подпишет модули) или
подпишите их своим ключом MOK.

Если в системе уже стоит драйвер tuxedo-drivers без патчей для MECHREVO,
удалите его: run.sh загрузит его вместо собранного здесь.

Лог демона: state/daemon.log. Сайт: https://github.com/AbyssMoon/open-revo-linux
