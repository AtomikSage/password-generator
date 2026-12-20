# Password Generator

Web version on a local server — dark UI in the style of network-fixer, no third-party libraries.

Two implementations in one repo: **Python** (`python/`) and **Rust** single-exe (`rust/` - prebuilt `.exe` in [Releases](https://github.com/AtomikSage/password-generator/releases)).

## Features

- length from 4 to 64 characters (slider);
- digits, special characters, exclusion of look-alike characters (l, 1, I, O, 0);
- cryptographically secure generator based on `secrets`;
- instant strength rating (badge: Weak / Medium / Strong);
- one-button copy to clipboard.

## Run - Python (`python/`)

Requires Python 3.10+. Double-click the `.py` file (or `Запуск.bat`) - the web UI opens at http://localhost:5001

## Run - Rust (`rust/`)

Download the `.exe` from [Releases](https://github.com/AtomikSage/password-generator/releases) and run it - the web UI opens at http://localhost:5004 (no console window, auto-shutdown when the tab is closed).

Build from source:

```powershell
cd rust
cargo build --release --target x86_64-pc-windows-gnu
```

---

# Генератор паролей

Веб-версия на локальном сервере — тёмный интерфейс в стиле network-fixer, без сторонних библиотек.

Две реализации в одном репо: **Python** (`python/`) и **Rust** — один `.exe` (`rust/`, готовый файл в [Releases](https://github.com/AtomikSage/password-generator/releases)).

## Возможности

- длина от 4 до 64 символов (ползунок);
- цифры, спецсимволы, исключение похожих символов (l, 1, I, O, 0);
- криптостойкий генератор на `secrets`;
- мгновенная оценка надёжности (бейдж: Слабый / Средний / Надёжный);
- копирование в буфер обмена одной кнопкой.

## Запуск — Python (`python/`)

Требуется Python 3.10+. Дважды кликните по `.py`-файлу (или `Запуск.bat`) — веб-интерфейс откроется на http://localhost:5001

## Запуск — Rust (`rust/`)

Скачайте `.exe` из [Releases](https://github.com/AtomikSage/password-generator/releases) и запустите — веб-интерфейс откроется на http://localhost:5004 (без консольного окна, авто-выключение при закрытии вкладки).

Сборка из исходников:

```powershell
cd rust
cargo build --release --target x86_64-pc-windows-gnu
```
