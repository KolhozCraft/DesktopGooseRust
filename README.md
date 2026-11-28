<div align="center">

# 🪿 DesktopGooseRust

**Open-source клон легендарного Desktop Goose для Windows, написанный на Rust & C++ с поддержкой модов.**

[![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)](https://rust-lang.org)
[![C++](https://img.shields.io/badge/C++-00599C?logo=c%2B%2B&logoColor=white)](https://isocpp.org)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?logo=windows&logoColor=white)]()
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://gnu.org)

</div>

---

## ✨ Возможности

* 🐾 **Гуляет по рабочему столу** — бегает поверх всех окон и оставляет за собой грязные следы.
* 🖱️ **Ворует курсор** — выбегает из-за края экрана, хватает мышку и утаскивает её в случайном направлении.
* 🖼️ **Таскает мемы и записки** — вытягивает на экран окна с картинками и текстовыми сообщениями.
* 🧩 **Поддержка модов (C++ / Rust)** — расширение поведения гуся через внешние библиотеки с готовыми шаблонами (`GooseModTemplates`).
* ⚡ **Нативность и скорость** — работает напрямую через Win32 API без тяжелых движков и лишних зависимостей.

> [!TIP]
> Хочешь добавить свои мемы? Просто закинь любые картинки в папку `Assets/Images/Memes` — и гусь начнет вытаскивать их сам!
> 
> **Поддерживаемые форматы:** `.png`, `.jpg` / `.jpeg`, `.bmp`, `.tiff`, `.gif` (у гифок показывается только первый кадр, анимации нет).
> **Не поддерживается:** `.webp`.
---

## 🚀 Быстрый старт

### 1. Запуск готовой сборки
1. Перейди во вкладку **[Releases](../../releases)** и скачай последний архив для Windows.
2. Распакуй архив в любую удобную папку или диск.
3. Открывай папку DesktopGooseRust v0.xx(в будущем и v1.xx)
4. Запусти `goose.exe`.

---

## 🛠️ Создание модов

В репозитории есть готовые шаблоны для написания модов на двух языках.

### C++ (`GooseModTemplates/cpp-mod`)

Рекомендуется использовать **Visual Studio 2022** (или CMake из состава VS).

```bash
cd GooseModTemplates/cpp-mod
mkdir build && cd build

# Сборка в Debug (для тестов)
cmake ..
cmake --build . --config Debug

# Сборка в Release (оптимизированная версия для игры)
cmake --build . --config Release

```

---

### Rust (`GooseModTemplates/rust-mod`)

```bash
cd GooseModTemplates/rust-mod

# Сборка в Debug (для тестов, компилируется быстрее)
cargo build

# Сборка в Release (оптимизированная версия для игры)
cargo build --release

```

## 📜 Лицензия

Проект распространяется под лицензией **GNU General Public License v3.0 (GPLv3)**. Подробности в файле [LICENSE](LICENSE).
