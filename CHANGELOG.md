# Changelog

## RustShell 0.4.0 Preview

Windows 11 x64 · один файл RustShell.exe · Material Expressive и Liquid

### 🇷🇺 Что нового

**Панель и меню «Пуск»**
- Отдельное сохранение положения и порядка островков для классической панели и режима островков.
- Свободное положение групп приложений и значков в классическом режиме. Пуск и поиск открываются у выбранной позиции в классике; плавающие меню выравниваются по монитору.
- Лупа, короткое или длинное поле поиска на панели. Поиск открывается пустым и показывает результаты при вводе; обычный Пуск сохраняет закреплённые и недавние приложения. Лупа реагирует на наведение.
- Правый клик по Пуску открывает быстрые системные инструменты.
- Настраиваемый отступ панели от края и отключаемое живое градиентное размытие под ней (при включённой прозрачности Windows 11).
- Плавное раскрытие календаря, погоды, лимитов ИИ и мониторинга из соответствующих островков, если плавающие меню выключены.

**Системная интеграция**
- Отдельный календарь на месяц с событиями выбранного дня.
- Отдельный индикатор громкости и яркости: не вытягивает всю панель поверх полноэкранного приложения.
- Rust Explorer можно назначить обработчиком обычных папок: Настройки → Общие → Windows → «Проводник RustShell по умолчанию». Тумблер обратим; `RustShell.exe --restore-explorer` возвращает прежний обработчик без завершения оболочки.
- Улучшены миниатюры окон и работа на нескольких мониторах. Настройки расположения классики и островков независимы.

**Установка и обновление**
- Скачайте **RustShell.exe**, закройте предыдущую версию и запустите новый файл. Настройки сохраняются.
- Уже установленная 0.3.9 может получить 0.4.0 через встроенный обновлятор.
- Штатный explorer.exe и системные диалоги Windows сохраняются. Полная замена оболочки не входит в этот Preview.
- `RustShell.exe --restore` возвращает панель Windows и прежний обработчик папок. Исходный код и лицензии доступны в репозитории и в автоматических архивах GitHub.

### 🇬🇧 What's new

**Taskbar and Start**
- Independent saved placement and island order for Classic and Islands.
- Free positioning for Classic app groups and icons. Classic Start and Search follow the chosen position; floating panels are centered on their own monitor.
- Optional search icon, short or long search box. Search opens empty until typing, while Start retains pinned and recent items. The search icon responds to hover.
- Right-click Start for quick system tools.
- Adjustable taskbar edge gap and an optional feathered live backdrop blur (requires Windows 11 transparency effects).
- Calendar, weather, AI limits and resource monitors expand from their related islands when floating panels are disabled.

**System integration**
- Separate monthly calendar with events for the selected day.
- Separate volume and brightness indicator without revealing the entire taskbar over fullscreen apps.
- Optional per-user Rust Explorer handler for ordinary filesystem folders: Settings → General → Windows → Default folder explorer. The switch is reversible; `RustShell.exe --restore-explorer` restores the previous handler without exiting the shell.
- Improved window previews and multi-monitor placement.

**Install and update**
- Download **RustShell.exe**, exit the previous version and run the new file. Your settings are retained.
- Existing 0.3.9 installations can update through the built-in updater.
- Windows Explorer and system file dialogs remain available. Full Windows shell replacement is not part of this Preview.
- `RustShell.exe --restore` restores the Windows taskbar and the previous folder handler. Source and licenses are available in the repository and GitHub's automatic source archives.
