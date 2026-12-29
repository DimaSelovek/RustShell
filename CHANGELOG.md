# Changelog

## RustShell 0.5.0 Preview — candidate (not published)

Windows 11 x64 · single RustShell.exe · Material Expressive / Liquid

### Новое / What's new

- Обновлена база Smooth до 0.7.0; сохранены Material, Liquid, Mica, прогрессивное размытие и встроенные инструменты RustShell. / Updated the Smooth base to 0.7.0 while retaining Material, Liquid, Mica, progressive blur and integrated RustShell tools.
- Панель сверху, снизу, слева и справа; отдельные свободные позиции островков и классики для каждого экрана. / Bar on all four edges, independently saved free island and classic placements per monitor.
- Виртуальные столы, заряд батареи и Bluetooth, GPU, объединённый CPU/RAM, Win+X, расширенные Пуск и поиск. / Virtual desktops, battery and Bluetooth status, GPU, combined CPU/RAM, Win+X, improved Start and search.
- Тексты песен — только по включению функции; поставщик получает данные о текущем исполнителе и названии. / Lyrics are opt-in; the provider receives current artist/title metadata.
- Настройки конфиденциальности для уведомлений, защищённая история буфера (DPAPI), фильтрация ключей и переносимые настройки без личных данных. / Notification privacy controls, DPAPI-protected clipboard history, secret filtering, and sanitized portable settings.
- Автоматическое приглушение уведомлений не обнаруживает каждый вид захвата, включая некоторые GPU-only записи; включайте «Не беспокоить» вручную. / Automatic capture privacy cannot detect every capture type, including some GPU-only recording; use Do Not Disturb manually.
- Автообновление сохраняет один канонический RustShell.exe и паузу в игре. / The integrated updater retains the canonical single RustShell.exe and gaming pause.
- Каждый островок можно выключить; скрытые приложения больше не занимают место, а настройки открываются через `RustShell.exe --settings`. / Every island can be turned off; hidden apps no longer reserve space, and `RustShell.exe --settings` always opens settings.
- Расширен OSD громкости и яркости: одно число в выделенной области, без перезапуска анимации плашки на каждом шаге. / Volume and brightness OSD uses a dedicated clipped label and no repeated shape animation on each level change.
- Плавающий OSD громкости и яркости учитывается в фактической высоте окна отрисовки, в том числе при появлении и исчезновении. Нативный тест проверяет все четыре стороны экрана. / The real drawing window now covers the entire volume/brightness OSD through its animation; native bounds tested on all four edges.
- Процессор, ОЗУ и GPU объединяются в один островок без дублирования. Каждый показатель открывает свои детали, GPU можно исключить из группы. / CPU, RAM and GPU now share one island with independent detail actions and an optional GPU toggle.
- Исправлена атрибуция нагрузки дочерних программ: самостоятельный процесс AMD не записывается на CMD или PowerShell. / Independent child processes no longer incorrectly attribute GPU, CPU and memory usage to an orphan or interactive command shell.
- Убран дублирующий выбор сторонних системных программ; встроенные Проводник и Диспетчер задач управляются прежними переключателями. / Removed the redundant Programs section; integrated Explorer and Task Manager toggles are unchanged.
- Добавлены новые плитки быстрых настроек, папки и список A–Z в «Пуске», OCR, QR-коды, почасовая погода, уведомления о загрузках, бейджи и прогресс копирования, сенсорное управление. / Quick settings tiles, Start folders and A–Z, OCR, QR codes, hourly weather, download notices, app badges and copy progress, touch handling.
- Preview: Windows 11 x64; ARM64, глобальная замена диалогов выбора файлов и explorer.exe не включены. Игровые сценарии и батарея ноутбука на реальном устройстве ещё не проверены. / Preview: Windows 11 x64; no ARM64 package, global file-dialog replacement or explorer.exe replacement. Live game and laptop-battery testing remain outstanding.

## RustShell 0.4.1 Preview

Windows 11 x64 · RustShell.exe · Material Expressive / Liquid

### Что нового

- **Прогрессивное размытие** под панелью. В «Настройки → Панель» выберите силу и направление усиления эффекта к краю экрана или к центру.
- **Mica** с четырьмя независимыми ползунками в «Настройки → Оформление». Отдельно регулируйте оттенок обоев для свёрнутых капсул, раскрытых панелей, Проводника и Диспетчера задач. При 0% сохраняется обычный фон. Для применения в утилитах откройте их заново.
- **Громкость**. При включённых настройках «Индикатор громкости и яркости» и «Клавиши громкости» RustShell обрабатывает нажатия и показывает одну плашку. Изменения звука из Windows больше не вызывают вторую плашку.
- **Проводник** быстрее открывает «Загрузки» и другие стандартные папки по команде «Показать в папке», когда RustShell назначен обработчиком папок.
- Параметры Mica и размытия можно экспортировать и импортировать вместе с остальными настройками.

### What's new

- **Progressive blur** under the taskbar. Set the intensity and direction in Settings → Bar.
- **Mica** intensity controls for collapsed islands, expanded panels, Explorer and Task Manager in Settings → Appearance. Set a slider to 0% to keep the usual background. Reopen the tools to apply changes.
- **Volume keys** now show a single indicator when both “Volume and brightness popup” and “Volume keys” are on. Windows audio changes no longer trigger a second popup.
- **Show in folder** opens Downloads and other common folders faster when RustShell handles folders.
- Portable settings now include Mica and progressive blur.

### Установка / Installation

Скачайте `RustShell.exe`. Для эффектов включите прозрачность в Windows 11. Команда `RustShell.exe --try` запускает пробный режим. Команда `RustShell.exe --restore` возвращает панель Windows и прежний обработчик папок.

Download `RustShell.exe`. Enable transparency effects in Windows 11. Use `RustShell.exe --try` for preview mode or `RustShell.exe --restore` to restore the Windows taskbar and previous folder handler.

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
