//! UI language: English / Russian / Ukrainian / German / Spanish. The choice is stored in the
//! registry and used by the taskbar strip menu, tooltips and messages. The first start follows the
//! Windows display language.
use std::sync::atomic::{AtomicU8, Ordering};

use windows::Win32::Globalization::GetUserDefaultUILanguage;

const SETTINGS_KEY: &str = "Software\\BatteryHub\\Taskbar";
const LANGUAGE_VALUE: &str = "Language";

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En = 0,
    Ru = 1,
    Uk = 2,
    De = 3,
    Es = 4,
}

pub const ALL_LANGS: [Lang; 5] = [Lang::En, Lang::Ru, Lang::Uk, Lang::De, Lang::Es];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
            Self::Uk => "uk",
            Self::De => "de",
            Self::Es => "es",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ru => "Русский",
            Self::Uk => "Українська",
            Self::De => "Deutsch",
            Self::Es => "Español",
        }
    }

    fn from_code(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "en" | "english" => Some(Self::En),
            "ru" | "russian" => Some(Self::Ru),
            "uk" | "ua" | "ukrainian" => Some(Self::Uk),
            "de" | "german" | "deutsch" => Some(Self::De),
            "es" | "spanish" | "español" | "espanol" => Some(Self::Es),
            _ => None,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0xFF);

fn system_lang() -> Lang {
    // LANGID low 10 bits = primary language: 0x19 Russian, 0x22 Ukrainian, 0x07 German,
    // 0x0A Spanish. Anything else starts in English.
    match unsafe { GetUserDefaultUILanguage() } & 0x03FF {
        0x0019 => Lang::Ru,
        0x0022 => Lang::Uk,
        0x0007 => Lang::De,
        0x000A => Lang::Es,
        _ => Lang::En,
    }
}

/// Reads the saved choice (or the Windows language on the first run).
pub fn init() {
    let lang = crate::util::reg_get_string(SETTINGS_KEY, LANGUAGE_VALUE)
        .as_deref()
        .and_then(Lang::from_code)
        .unwrap_or_else(system_lang);
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::Ru,
        2 => Lang::Uk,
        3 => Lang::De,
        4 => Lang::Es,
        _ => Lang::En,
    }
}

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
    crate::util::reg_set_string(SETTINGS_KEY, LANGUAGE_VALUE, lang.code());
}

/// Fixed UI strings.
pub struct Texts {
    pub language: &'static str,
    pub refresh_devices: &'static str,
    pub refresh_levels: &'static str,
    pub refresh_every: &'static str,
    pub refresh_on_change: &'static str,
    pub background: &'static str,
    pub charging_pulse: &'static str,
    pub position: &'static str,
    pub next_to_tray: &'static str,
    pub height: &'static str,
    pub centred: &'static str,
    pub show_widget_on: &'static str,
    pub all_monitors: &'static str,
    pub main_monitor_only: &'static str,
    pub chosen_monitor_gone: &'static str,
    pub autostart: &'static str,
    pub auto_update: &'static str,
    pub silent_update: &'static str,
    pub request_support: &'static str,
    pub check_updates: &'static str,
    pub checking_updates: &'static str,
    pub exit: &'static str,
    pub history: &'static str,
    pub icon: &'static str,
    pub icon_file: &'static str,
    pub icon_auto: &'static str,
    pub icon_reset: &'static str,
    pub icon_size: &'static str,
    pub icon_not_found: &'static str,
    pub hide_device: &'static str,
    pub show_device: &'static str,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub charge_indicator: &'static str,
    pub show_percent: &'static str,
    pub show_battery: &'static str,
    pub show_battery_percent: &'static str,
    pub icon_set: &'static str,
    pub icons_old: &'static str,
    pub icons_new: &'static str,
    pub dnd: &'static str,
    pub red_warning: &'static str,
    pub default_suffix: &'static str,
    pub on_battery: &'static str,
    pub charging: &'static str,
    pub fully_charged: &'static str,
    pub disconnected: &'static str,
    pub asleep_last: &'static str,
    pub asleep_suffix: &'static str,
    pub full_suffix: &'static str,
    pub charging_suffix: &'static str,
    pub no_devices: &'static str,
}

pub static EN: Texts = Texts {
    language: "Language",
    refresh_devices: "Refresh devices",
    refresh_levels: "Refresh battery levels",
    refresh_every: "Refresh battery every",
    refresh_on_change: "Refresh when a device connects or disconnects",
    background: "Background behind taskbar text (for translucent taskbars)",
    charging_pulse: "Pulse the charging bolt",
    position: "Position on the taskbar",
    next_to_tray: "Next to the notification area",
    height: "Height on the taskbar",
    centred: "Centred",
    show_widget_on: "Show widget on",
    all_monitors: "All monitors",
    main_monitor_only: "Main monitor only",
    chosen_monitor_gone: "Chosen monitor (not connected, shown on main)",
    autostart: "Automatically start with Windows",
    auto_update: "Automatically check for updates",
    silent_update: "Install updates silently",
    request_support: "Request support for a device...",
    check_updates: "Check for updates...",
    checking_updates: "Checking for updates...",
    exit: "Exit",
    history: "Battery history...",
    icon: "Icon",
    icon_file: "Choose file...",
    icon_auto: "Find by device name",
    icon_reset: "Reset icon",
    icon_size: "Icon size",
    icon_not_found: "No device image found. Choose a PNG/ICO file instead.",
    hide_device: "Hide device",
    show_device: "Show device",
    move_up: "Move up",
    move_down: "Move down",
    charge_indicator: "Charge indicator",
    show_percent: "Percentage",
    show_battery: "Battery icon",
    show_battery_percent: "Battery + percentage",
    icon_set: "Icon set",
    icons_old: "Old",
    icons_new: "New",
    dnd: "Do not disturb",
    red_warning: "Red warning at or below:",
    default_suffix: "  (default)",
    on_battery: "on battery",
    charging: "charging",
    fully_charged: "fully charged",
    disconnected: "disconnected",
    asleep_last: "asleep, last known level",
    asleep_suffix: " (asleep)",
    full_suffix: " (full)",
    charging_suffix: " (charging)",
    no_devices: "BatteryHub: no devices found",
};

pub static RU: Texts = Texts {
    language: "Язык",
    refresh_devices: "Обновить устройства",
    refresh_levels: "Обновить заряд",
    refresh_every: "Обновлять заряд каждые",
    refresh_on_change: "Обновлять при подключении/отключении устройства",
    background: "Фон под текстом панели задач (для прозрачных панелей)",
    charging_pulse: "Пульсация молнии при зарядке",
    position: "Положение на панели задач",
    next_to_tray: "Рядом с областью уведомлений",
    height: "Высота на панели задач",
    centred: "По центру",
    show_widget_on: "Показывать виджет на",
    all_monitors: "Все мониторы",
    main_monitor_only: "Только основной монитор",
    chosen_monitor_gone: "Выбранный монитор (не подключён, показывается на основном)",
    autostart: "Запускать при входе в Windows",
    auto_update: "Автоматически проверять обновления",
    silent_update: "Устанавливать обновления без запросов",
    request_support: "Запросить поддержку устройства...",
    check_updates: "Проверить обновления...",
    checking_updates: "Проверка обновлений...",
    exit: "Выход",
    history: "История заряда...",
    icon: "Иконка",
    icon_file: "Выбрать файл...",
    icon_auto: "Найти по названию",
    icon_reset: "Сбросить иконку",
    icon_size: "Размер иконки",
    icon_not_found: "Изображение устройства не найдено. Выберите PNG/ICO вручную.",
    hide_device: "Скрыть устройство",
    show_device: "Показать устройство",
    move_up: "Переместить выше",
    move_down: "Переместить ниже",
    charge_indicator: "Индикатор заряда",
    show_percent: "Проценты",
    show_battery: "Иконка батареи",
    show_battery_percent: "Батарея и проценты",
    icon_set: "Набор иконок",
    icons_old: "Старые",
    icons_new: "Новые",
    dnd: "Не беспокоить",
    red_warning: "Красный при заряде не выше:",
    default_suffix: "  (по умолчанию)",
    on_battery: "от батареи",
    charging: "заряжается",
    fully_charged: "полностью заряжено",
    disconnected: "отключено",
    asleep_last: "спит, последний известный заряд",
    asleep_suffix: " (спит)",
    full_suffix: " (полный)",
    charging_suffix: " (заряжается)",
    no_devices: "BatteryHub: устройства не найдены",
};

pub static UK: Texts = Texts {
    language: "Мова",
    refresh_devices: "Оновити пристрої",
    refresh_levels: "Оновити заряд",
    refresh_every: "Оновлювати заряд кожні",
    refresh_on_change: "Оновлювати при підключенні/відключенні пристрою",
    background: "Фон під текстом панелі завдань (для прозорих панелей)",
    charging_pulse: "Пульсація блискавки під час заряджання",
    position: "Положення на панелі завдань",
    next_to_tray: "Поруч із областю сповіщень",
    height: "Висота на панелі завдань",
    centred: "По центру",
    show_widget_on: "Показувати віджет на",
    all_monitors: "Усі монітори",
    main_monitor_only: "Лише основний монітор",
    chosen_monitor_gone: "Вибраний монітор (не підключено, показується на основному)",
    autostart: "Запускати під час входу у Windows",
    auto_update: "Автоматично перевіряти оновлення",
    silent_update: "Встановлювати оновлення без запитів",
    request_support: "Запросити підтримку пристрою...",
    check_updates: "Перевірити оновлення...",
    checking_updates: "Перевірка оновлень...",
    exit: "Вихід",
    history: "Історія заряду...",
    icon: "Іконка",
    icon_file: "Вибрати файл...",
    icon_auto: "Знайти за назвою",
    icon_reset: "Скинути іконку",
    icon_size: "Розмір іконки",
    icon_not_found: "Зображення пристрою не знайдено. Виберіть PNG/ICO вручну.",
    hide_device: "Приховати пристрій",
    show_device: "Показати пристрій",
    move_up: "Перемістити вгору",
    move_down: "Перемістити вниз",
    charge_indicator: "Індикатор заряду",
    show_percent: "Відсотки",
    show_battery: "Іконка батареї",
    show_battery_percent: "Батарея та відсотки",
    icon_set: "Набір іконок",
    icons_old: "Старі",
    icons_new: "Нові",
    dnd: "Не турбувати",
    red_warning: "Червоний при заряді не вище:",
    default_suffix: "  (за замовчуванням)",
    on_battery: "від батареї",
    charging: "заряджається",
    fully_charged: "повністю заряджено",
    disconnected: "відключено",
    asleep_last: "спить, останній відомий заряд",
    asleep_suffix: " (спить)",
    full_suffix: " (повний)",
    charging_suffix: " (заряджається)",
    no_devices: "BatteryHub: пристроїв не знайдено",
};

pub static DE: Texts = Texts {
    language: "Sprache",
    refresh_devices: "Geräte aktualisieren",
    refresh_levels: "Akkustand aktualisieren",
    refresh_every: "Akkustand aktualisieren alle",
    refresh_on_change: "Aktualisieren, wenn ein Gerät verbunden oder getrennt wird",
    background: "Hintergrund hinter dem Text der Taskleiste (für transparente Taskleisten)",
    charging_pulse: "Blitz beim Laden pulsieren lassen",
    position: "Position auf der Taskleiste",
    next_to_tray: "Neben dem Infobereich",
    height: "Höhe auf der Taskleiste",
    centred: "Zentriert",
    show_widget_on: "Widget anzeigen auf",
    all_monitors: "Alle Monitore",
    main_monitor_only: "Nur Hauptmonitor",
    chosen_monitor_gone: "Gewählter Monitor (nicht verbunden, wird am Hauptmonitor angezeigt)",
    autostart: "Automatisch mit Windows starten",
    auto_update: "Automatisch nach Updates suchen",
    silent_update: "Updates ohne Nachfrage installieren",
    request_support: "Geräteunterstützung anfragen...",
    check_updates: "Nach Updates suchen...",
    checking_updates: "Suche nach Updates...",
    exit: "Beenden",
    history: "Akkulaufzeit...",
    icon: "Symbol",
    icon_file: "Datei wählen...",
    icon_auto: "Nach Gerätenamen suchen",
    icon_reset: "Symbol zurücksetzen",
    icon_size: "Symbolgröße",
    icon_not_found: "Kein Gerätebild gefunden. Wählen Sie eine PNG/ICO-Datei.",
    hide_device: "Gerät ausblenden",
    show_device: "Gerät einblenden",
    move_up: "Nach oben verschieben",
    move_down: "Nach unten verschieben",
    charge_indicator: "Ladeanzeige",
    show_percent: "Prozent",
    show_battery: "Batteriesymbol",
    show_battery_percent: "Batterie + Prozent",
    icon_set: "Symbolsatz",
    icons_old: "Alt",
    icons_new: "Neu",
    dnd: "Nicht stören",
    red_warning: "Rot bei Ladestand bis:",
    default_suffix: "  (Standard)",
    on_battery: "im Akkubetrieb",
    charging: "wird geladen",
    fully_charged: "voll geladen",
    disconnected: "getrennt",
    asleep_last: "im Ruhezustand, zuletzt bekannter Stand",
    asleep_suffix: " (Ruhezustand)",
    full_suffix: " (voll)",
    charging_suffix: " (wird geladen)",
    no_devices: "BatteryHub: keine Geräte gefunden",
};

pub static ES: Texts = Texts {
    language: "Idioma",
    refresh_devices: "Actualizar dispositivos",
    refresh_levels: "Actualizar nivel de batería",
    refresh_every: "Actualizar batería cada",
    refresh_on_change: "Actualizar al conectar o desconectar un dispositivo",
    background: "Fondo tras el texto de la barra de tareas (para barras transparentes)",
    charging_pulse: "Pulsar el rayo al cargar",
    position: "Posición en la barra de tareas",
    next_to_tray: "Junto al área de notificación",
    height: "Altura en la barra de tareas",
    centred: "Centrado",
    show_widget_on: "Mostrar widget en",
    all_monitors: "Todos los monitores",
    main_monitor_only: "Solo el monitor principal",
    chosen_monitor_gone: "Monitor elegido (no conectado, se muestra en el principal)",
    autostart: "Iniciar automáticamente con Windows",
    auto_update: "Buscar actualizaciones automáticamente",
    silent_update: "Instalar actualizaciones sin preguntar",
    request_support: "Solicitar soporte para un dispositivo...",
    check_updates: "Buscar actualizaciones...",
    checking_updates: "Buscando actualizaciones...",
    exit: "Salir",
    history: "Historial de batería...",
    icon: "Icono",
    icon_file: "Elegir archivo...",
    icon_auto: "Buscar por nombre",
    icon_reset: "Restablecer icono",
    icon_size: "Tamaño del icono",
    icon_not_found: "No se encontró una imagen del dispositivo. Elija un PNG/ICO.",
    hide_device: "Ocultar dispositivo",
    show_device: "Mostrar dispositivo",
    move_up: "Mover hacia arriba",
    move_down: "Mover hacia abajo",
    charge_indicator: "Indicador de carga",
    show_percent: "Porcentaje",
    show_battery: "Icono de batería",
    show_battery_percent: "Batería + porcentaje",
    icon_set: "Conjunto de iconos",
    icons_old: "Antiguos",
    icons_new: "Nuevos",
    dnd: "No molestar",
    red_warning: "Rojo con carga igual o inferior a:",
    default_suffix: "  (predeterminado)",
    on_battery: "con batería",
    charging: "cargando",
    fully_charged: "completamente cargado",
    disconnected: "desconectado",
    asleep_last: "en reposo, último nivel conocido",
    asleep_suffix: " (en reposo)",
    full_suffix: " (lleno)",
    charging_suffix: " (cargando)",
    no_devices: "BatteryHub: no se encontraron dispositivos",
};

pub fn t() -> &'static Texts {
    match current() {
        Lang::Ru => &RU,
        Lang::Uk => &UK,
        Lang::De => &DE,
        Lang::Es => &ES,
        Lang::En => &EN,
    }
}

/// Strings of the "Request support for a device" window.
pub struct ReportTexts {
    pub title: &'static str,
    pub intro: &'static str,
    pub device: &'static str,
    pub scanning_devices: &'static str,
    pub model: &'static str,
    pub type_label: &'static str,
    pub type_names: [&'static str; 5],
    pub name: &'static str,
    pub notes: &'static str,
    pub preview: &'static str,
    pub scanning_status: &'static str,
    pub copy: &'static str,
    pub send: &'static str,
    pub close: &'static str,
    pub not_in_list: &'static str,
    pub pick_status: &'static str,
    pub title_prefix: &'static str,
    pub empty_model: &'static str,
    pub opened: &'static str,
    pub failed_copied: &'static str,
    pub failed: &'static str,
    pub copied_full: &'static str,
    pub copy_failed: &'static str,
}

pub static REPORT_EN: ReportTexts = ReportTexts {
    title: "BatteryHub: request support for a device",
    intro: "Is one of your devices not shown? Pick it below. Send opens a new issue on the project's GitHub page, filled in with what is shown here; you check it and submit it there (a GitHub account is needed).",
    device: "Device",
    scanning_devices: "Scanning devices...",
    model: "Device name (as it's sold)",
    type_label: "Type",
    type_names: ["mouse", "keyboard", "headset", "controller", "other"],
    name: "Your name (optional, shown in the GitHub issue)",
    notes: "Anything else we should know? (optional)",
    preview: "This is exactly what the GitHub issue will contain (in English):",
    scanning_status: "Scanning your devices...",
    copy: "Copy full report",
    send: "Send",
    close: "Close",
    not_in_list: "My device is not in this list",
    pick_status: "Pick the device that isn't shown. Devices with a vendor-specific interface or audio are listed first.",
    title_prefix: "Title:",
    empty_model: "(type the device name)",
    opened: "GitHub opened in your browser with the request filled in. Check it and click Create to submit it. Thank you!",
    failed_copied: "Couldn't open the browser. The request is copied: paste it into a new issue at github.com/champion3k/batteryhub-rust/issues.",
    failed: "Couldn't open the browser. Please open a new issue at github.com/champion3k/batteryhub-rust/issues.",
    copied_full: "The full report (with every device BatteryHub sees) is copied. Paste it into the GitHub issue if we ask for more details.",
    copy_failed: "Couldn't copy to the clipboard. Please try again.",
};

pub static REPORT_RU: ReportTexts = ReportTexts {
    title: "BatteryHub: запрос поддержки устройства",
    intro: "Устройства нет в списке? Выберите его ниже. «Отправить» откроет новую задачу на GitHub проекта с заполненными данными; проверьте её и отправьте там (нужен аккаунт GitHub).",
    device: "Устройство",
    scanning_devices: "Поиск устройств...",
    model: "Название устройства (как в продаже)",
    type_label: "Тип",
    type_names: ["мышь", "клавиатура", "наушники", "геймпад", "другое"],
    name: "Ваше имя (необязательно, будет видно в задаче GitHub)",
    notes: "Что ещё стоит знать? (необязательно)",
    preview: "Именно это попадёт в задачу на GitHub (текст на английском):",
    scanning_status: "Сканирую устройства...",
    copy: "Копировать полный отчёт",
    send: "Отправить",
    close: "Закрыть",
    not_in_list: "Моего устройства нет в списке",
    pick_status: "Выберите устройство, которого нет в списке. Устройства с vendor-интерфейсом или аудио идут первыми.",
    title_prefix: "Заголовок:",
    empty_model: "(введите название устройства)",
    opened: "GitHub открыт в браузере с заполненным запросом. Проверьте его и нажмите Create, чтобы отправить. Спасибо!",
    failed_copied: "Не удалось открыть браузер. Запрос скопирован: вставьте его в новую задачу на github.com/champion3k/batteryhub-rust/issues.",
    failed: "Не удалось открыть браузер. Откройте новую задачу на github.com/champion3k/batteryhub-rust/issues.",
    copied_full: "Полный отчёт (со всеми устройствами, которые видит BatteryHub) скопирован. Вставьте его в задачу GitHub, если попросят подробности.",
    copy_failed: "Не удалось скопировать в буфер обмена. Попробуйте ещё раз.",
};

pub static REPORT_UK: ReportTexts = ReportTexts {
    title: "BatteryHub: запит підтримки пристрою",
    intro: "Пристрою немає у списку? Виберіть його нижче. «Надіслати» відкриє нове завдання на GitHub проєкту із заповненими даними; перевірте його й надішліть там (потрібен акаунт GitHub).",
    device: "Пристрій",
    scanning_devices: "Пошук пристроїв...",
    model: "Назва пристрою (як у продажу)",
    type_label: "Тип",
    type_names: ["миша", "клавіатура", "навушники", "геймпад", "інше"],
    name: "Ваше ім'я (необов'язково, буде видно в завданні GitHub)",
    notes: "Що ще варто знати? (необов'язково)",
    preview: "Саме це потрапить у завдання на GitHub (текст англійською):",
    scanning_status: "Сканую пристрої...",
    copy: "Копіювати повний звіт",
    send: "Надіслати",
    close: "Закрити",
    not_in_list: "Мого пристрою немає у списку",
    pick_status: "Виберіть пристрій, якого немає у списку. Пристрої з vendor-інтерфейсом або аудіо йдуть першими.",
    title_prefix: "Заголовок:",
    empty_model: "(введіть назву пристрою)",
    opened: "GitHub відкрито в браузері із заповненим запитом. Перевірте його й натисніть Create, щоб надіслати. Дякуємо!",
    failed_copied: "Не вдалося відкрити браузер. Запит скопійовано: вставте його в нове завдання на github.com/champion3k/batteryhub-rust/issues.",
    failed: "Не вдалося відкрити браузер. Відкрийте нове завдання на github.com/champion3k/batteryhub-rust/issues.",
    copied_full: "Повний звіт (з усіма пристроями, які бачить BatteryHub) скопійовано. Вставте його в завдання GitHub, якщо попросять подробиці.",
    copy_failed: "Не вдалося скопіювати до буфера обміну. Спробуйте ще раз.",
};

pub static REPORT_DE: ReportTexts = ReportTexts {
    title: "BatteryHub: Geräteunterstützung anfragen",
    intro: "Ein Gerät fehlt? Wählen Sie es unten. „Senden“ öffnet ein neues Issue auf der GitHub-Seite des Projekts mit den hier gezeigten Daten; prüfen und senden Sie es dort (GitHub-Konto nötig).",
    device: "Gerät",
    scanning_devices: "Geräte werden gesucht...",
    model: "Gerätename (wie verkauft)",
    type_label: "Typ",
    type_names: ["Maus", "Tastatur", "Headset", "Controller", "andere"],
    name: "Ihr Name (optional, im GitHub-Issue sichtbar)",
    notes: "Noch etwas, das wir wissen sollten? (optional)",
    preview: "Genau das wird im GitHub-Issue stehen (auf Englisch):",
    scanning_status: "Ihre Geräte werden gesucht...",
    copy: "Vollständigen Bericht kopieren",
    send: "Senden",
    close: "Schließen",
    not_in_list: "Mein Gerät fehlt in dieser Liste",
    pick_status: "Wählen Sie das fehlende Gerät. Geräte mit herstellerspezifischer Schnittstelle oder Audio stehen oben.",
    title_prefix: "Titel:",
    empty_model: "(Gerätenamen eingeben)",
    opened: "GitHub wurde mit der ausgefüllten Anfrage geöffnet. Prüfen Sie sie und klicken Sie auf Create. Danke!",
    failed_copied: "Browser konnte nicht geöffnet werden. Die Anfrage ist kopiert: fügen Sie sie in ein neues Issue auf github.com/champion3k/batteryhub-rust/issues ein.",
    failed: "Browser konnte nicht geöffnet werden. Öffnen Sie ein neues Issue auf github.com/champion3k/batteryhub-rust/issues.",
    copied_full: "Der vollständige Bericht (mit allen Geräten, die BatteryHub sieht) ist kopiert. Fügen Sie ihn ins GitHub-Issue ein, wenn wir Details brauchen.",
    copy_failed: "Kopieren in die Zwischenablage fehlgeschlagen. Bitte erneut versuchen.",
};

pub static REPORT_ES: ReportTexts = ReportTexts {
    title: "BatteryHub: solicitar soporte para un dispositivo",
    intro: "¿Falta un dispositivo? Elígelo abajo. «Enviar» abre una incidencia nueva en GitHub con estos datos; revísala y envíala allí (hace falta una cuenta de GitHub).",
    device: "Dispositivo",
    scanning_devices: "Buscando dispositivos...",
    model: "Nombre del dispositivo (como se vende)",
    type_label: "Tipo",
    type_names: ["ratón", "teclado", "auriculares", "mando", "otro"],
    name: "Su nombre (opcional, visible en la incidencia)",
    notes: "¿Algo más que debamos saber? (opcional)",
    preview: "Esto es exactamente lo que contendrá la incidencia (en inglés):",
    scanning_status: "Buscando sus dispositivos...",
    copy: "Copiar informe completo",
    send: "Enviar",
    close: "Cerrar",
    not_in_list: "Mi dispositivo no está en la lista",
    pick_status: "Elija el dispositivo que falta. Los dispositivos con interfaz específica o audio aparecen primero.",
    title_prefix: "Título:",
    empty_model: "(escriba el nombre del dispositivo)",
    opened: "GitHub se abrió con la solicitud rellenada. Revísela y pulse Create. ¡Gracias!",
    failed_copied: "No se pudo abrir el navegador. La solicitud está copiada: péguela en una incidencia nueva en github.com/champion3k/batteryhub-rust/issues.",
    failed: "No se pudo abrir el navegador. Abra una incidencia nueva en github.com/champion3k/batteryhub-rust/issues.",
    copied_full: "El informe completo (con todos los dispositivos que ve BatteryHub) está copiado. Péguelo en la incidencia si pedimos más detalles.",
    copy_failed: "No se pudo copiar al portapapeles. Inténtelo de nuevo.",
};

pub fn report() -> &'static ReportTexts {
    match current() {
        Lang::Ru => &REPORT_RU,
        Lang::Uk => &REPORT_UK,
        Lang::De => &REPORT_DE,
        Lang::Es => &REPORT_ES,
        Lang::En => &REPORT_EN,
    }
}

pub struct HistoryTexts {
    pub title: &'static str,
    pub language: &'static str,
    pub device: &'static str,
    pub range: &'static str,
    pub h24: &'static str,
    pub d7: &'static str,
    pub d30: &'static str,
    pub latest: &'static str,
    pub minimum: &'static str,
    pub maximum: &'static str,
    pub change: &'static str,
    pub samples: &'static str,
    pub rate: &'static str,
    pub eta: &'static str,
    pub full: &'static str,
    pub no_data: &'static str,
    pub charging: &'static str,
    pub on_battery: &'static str,
    pub chart_title: &'static str,
    pub chart_sub: &'static str,
    pub insufficient: &'static str,
    pub generated: &'static str,
    pub theme: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub heatmap_title: &'static str,
    pub heatmap_sub: &'static str,
    pub event_charge: &'static str,
    pub event_unplug: &'static str,
    pub collapse: &'static str,
    pub expand: &'static str,
}

pub static HISTORY_EN: HistoryTexts = HistoryTexts {
    title: "Battery history",
    language: "Language",
    device: "Device",
    range: "Range",
    h24: "24 hours",
    d7: "7 days",
    d30: "30 days",
    latest: "Latest",
    minimum: "Minimum",
    maximum: "Maximum",
    change: "Change",
    samples: "samples",
    rate: "Discharge",
    eta: "Time to empty",
    full: "Time to full",
    no_data: "No history yet. Let BatteryHub run for a while.",
    charging: "Charging",
    on_battery: "On battery",
    chart_title: "Battery level",
    chart_sub: "Hover the chart for exact values",
    insufficient: "Not enough data for an estimate yet",
    generated: "Generated",
    theme: "Theme",
    light: "Light theme",
    dark: "Dark theme",
    heatmap_title: "Month at a glance",
    heatmap_sub: "Average charge by hour, last 30 days",
    event_charge: "on power",
    event_unplug: "unplugged",
    collapse: "Collapse",
    expand: "Expand",
};

pub static HISTORY_RU: HistoryTexts = HistoryTexts {
    title: "История заряда",
    language: "Язык",
    device: "Устройство",
    range: "Период",
    h24: "24 часа",
    d7: "7 дней",
    d30: "30 дней",
    latest: "Сейчас",
    minimum: "Минимум",
    maximum: "Максимум",
    change: "Изменение",
    samples: "точек",
    rate: "Разряд",
    eta: "До нуля",
    full: "До полного",
    no_data: "Истории пока нет. Дайте BatteryHub поработать.",
    charging: "Заряжается",
    on_battery: "От батареи",
    chart_title: "Уровень заряда",
    chart_sub: "Наведите на график для точных значений",
    insufficient: "Пока мало данных для прогноза",
    generated: "Сформировано",
    theme: "Тема",
    light: "Светлая тема",
    dark: "Тёмная тема",
    heatmap_title: "Месяц как на ладони",
    heatmap_sub: "Средний заряд по часам за 30 дней",
    event_charge: "на зарядке",
    event_unplug: "снято",
    collapse: "Свернуть",
    expand: "Развернуть",
};

pub static HISTORY_UK: HistoryTexts = HistoryTexts {
    title: "Історія заряду",
    language: "Мова",
    device: "Пристрій",
    range: "Період",
    h24: "24 години",
    d7: "7 днів",
    d30: "30 днів",
    latest: "Зараз",
    minimum: "Мінімум",
    maximum: "Максимум",
    change: "Зміна",
    samples: "точок",
    rate: "Розряд",
    eta: "До нуля",
    full: "До повного",
    no_data: "Історії ще немає. Дайте BatteryHub попрацювати.",
    charging: "Заряджається",
    on_battery: "Від батареї",
    chart_title: "Рівень заряду",
    chart_sub: "Наведіть на графік для точних значень",
    insufficient: "Поки мало даних для прогнозу",
    generated: "Сформовано",
    theme: "Тема",
    light: "Світла тема",
    dark: "Темна тема",
    heatmap_title: "Місяць як на долоні",
    heatmap_sub: "Середній заряд за годинами за 30 днів",
    event_charge: "на зарядці",
    event_unplug: "знято",
    collapse: "Згорнути",
    expand: "Розгорнути",
};

pub static HISTORY_DE: HistoryTexts = HistoryTexts {
    title: "Akkulaufzeit",
    language: "Sprache",
    device: "Gerät",
    range: "Zeitraum",
    h24: "24 Stunden",
    d7: "7 Tage",
    d30: "30 Tage",
    latest: "Aktuell",
    minimum: "Minimum",
    maximum: "Maximum",
    change: "Änderung",
    samples: "Messpunkte",
    rate: "Entladung",
    eta: "Restlaufzeit",
    full: "Ladezeit",
    no_data: "Noch keine Historie. Lassen Sie BatteryHub eine Weile laufen.",
    charging: "Wird geladen",
    on_battery: "Im Akkubetrieb",
    chart_title: "Ladestand",
    chart_sub: "Für genaue Werte über das Diagramm fahren",
    insufficient: "Noch zu wenig Daten für eine Schätzung",
    generated: "Erstellt",
    theme: "Design",
    light: "Helles Design",
    dark: "Dunkles Design",
    heatmap_title: "Monat auf einen Blick",
    heatmap_sub: "Durchschnittlicher Ladestand pro Stunde, letzte 30 Tage",
    event_charge: "am Strom",
    event_unplug: "getrennt",
    collapse: "Einklappen",
    expand: "Ausklappen",
};

pub static HISTORY_ES: HistoryTexts = HistoryTexts {
    title: "Historial de batería",
    language: "Idioma",
    device: "Dispositivo",
    range: "Periodo",
    h24: "24 horas",
    d7: "7 días",
    d30: "30 días",
    latest: "Ahora",
    minimum: "Mínimo",
    maximum: "Máximo",
    change: "Cambio",
    samples: "muestras",
    rate: "Descarga",
    eta: "Hasta agotarse",
    full: "Hasta llenar",
    no_data: "Aún no hay historial. Deje BatteryHub funcionando un rato.",
    charging: "Cargando",
    on_battery: "Con batería",
    chart_title: "Nivel de batería",
    chart_sub: "Pase el cursor por el gráfico para ver valores exactos",
    insufficient: "Aún no hay datos suficientes para una estimación",
    generated: "Generado",
    theme: "Tema",
    light: "Tema claro",
    dark: "Tema oscuro",
    heatmap_title: "El mes de un vistazo",
    heatmap_sub: "Carga media por hora, últimos 30 días",
    event_charge: "cargando",
    event_unplug: "desconectado",
    collapse: "Contraer",
    expand: "Expandir",
};

pub fn history_for(lang: Lang) -> &'static HistoryTexts {
    match lang {
        Lang::Ru => &HISTORY_RU,
        Lang::Uk => &HISTORY_UK,
        Lang::De => &HISTORY_DE,
        Lang::Es => &HISTORY_ES,
        Lang::En => &HISTORY_EN,
    }
}

pub fn history() -> &'static HistoryTexts {
    history_for(current())
}

pub fn low_battery(name: &str, percent: i32) -> String {
    match current() {
        Lang::Ru => format!("Низкий заряд: {name} — {percent}%"),
        Lang::Uk => format!("Низький заряд: {name} — {percent}%"),
        Lang::De => format!("Schwacher Akku: {name} — {percent}%"),
        Lang::Es => format!("Batería baja: {name} — {percent}%"),
        Lang::En => format!("Low battery: {name} — {percent}%"),
    }
}

pub fn charging_started(name: &str) -> String {
    match current() {
        Lang::Ru => format!("Зарядка началась: {name}"),
        Lang::Uk => format!("Заряджання почалося: {name}"),
        Lang::De => format!("Laden gestartet: {name}"),
        Lang::Es => format!("Carga iniciada: {name}"),
        Lang::En => format!("Charging started: {name}"),
    }
}

pub fn duration(hours: f64) -> String {
    match current() {
        Lang::Ru if hours < 1.0 => format!("{:.0} мин", (hours * 60.0).max(1.0)),
        Lang::Ru if hours < 24.0 => format!("{:.0} ч", hours.max(1.0)),
        Lang::Ru => format!("{:.0} д", (hours / 24.0).max(1.0)),
        Lang::Uk if hours < 1.0 => format!("{:.0} хв", (hours * 60.0).max(1.0)),
        Lang::Uk if hours < 24.0 => format!("{:.0} год", hours.max(1.0)),
        Lang::Uk => format!("{:.0} д", (hours / 24.0).max(1.0)),
        Lang::De if hours < 1.0 => format!("{:.0} Min.", (hours * 60.0).max(1.0)),
        Lang::De if hours < 24.0 => format!("{:.0} Std.", hours.max(1.0)),
        Lang::De => format!("{:.0} T.", (hours / 24.0).max(1.0)),
        Lang::Es if hours < 1.0 => format!("{:.0} min", (hours * 60.0).max(1.0)),
        Lang::Es if hours < 24.0 => format!("{:.0} h", hours.max(1.0)),
        Lang::Es => format!("{:.0} d", (hours / 24.0).max(1.0)),
        Lang::En if hours < 1.0 => format!("{:.0} min", (hours * 60.0).max(1.0)),
        Lang::En if hours < 24.0 => format!("{:.0} h", hours.max(1.0)),
        Lang::En => format!("{:.0} d", (hours / 24.0).max(1.0)),
    }
}

pub fn fully_charged(name: &str) -> String {
    match current() {
        Lang::Ru => format!("{name}: полностью заряжено"),
        Lang::Uk => format!("{name}: повністю заряджено"),
        Lang::De => format!("{name}: voll geladen"),
        Lang::Es => format!("{name}: completamente cargado"),
        Lang::En => format!("{name}: fully charged"),
    }
}

pub fn update_title() -> &'static str {
    match current() {
        Lang::Ru => "BatteryHub — проверка обновлений",
        Lang::Uk => "BatteryHub — перевірка оновлень",
        Lang::De => "BatteryHub - Nach Updates suchen",
        Lang::Es => "BatteryHub - Buscar actualizaciones",
        Lang::En => "BatteryHub - Check for updates",
    }
}

pub fn interval(minutes: u32) -> String {
    match (current(), minutes) {
        (Lang::Ru, 1) => "1 минута".into(),
        (Lang::Ru, 5) => "5 минут".into(),
        (Lang::Ru, 10) => "10 минут".into(),
        (Lang::Ru, 30) => "30 минут".into(),
        (Lang::Ru, 60) => "1 час".into(),
        (Lang::Ru, m) => format!("{m} минут"),
        (Lang::Uk, 1) => "1 хвилина".into(),
        (Lang::Uk, 5) => "5 хвилин".into(),
        (Lang::Uk, 10) => "10 хвилин".into(),
        (Lang::Uk, 30) => "30 хвилин".into(),
        (Lang::Uk, 60) => "1 година".into(),
        (Lang::Uk, m) => format!("{m} хвилин"),
        (Lang::De, 1) => "1 Minute".into(),
        (Lang::De, 5) => "5 Minuten".into(),
        (Lang::De, 10) => "10 Minuten".into(),
        (Lang::De, 30) => "30 Minuten".into(),
        (Lang::De, 60) => "1 Stunde".into(),
        (Lang::De, m) => format!("{m} Minuten"),
        (Lang::Es, 1) => "1 minuto".into(),
        (Lang::Es, 5) => "5 minutos".into(),
        (Lang::Es, 10) => "10 minutos".into(),
        (Lang::Es, 30) => "30 minutos".into(),
        (Lang::Es, 60) => "1 hora".into(),
        (Lang::Es, m) => format!("{m} minutos"),
        (Lang::En, 1) => "1 minute".into(),
        (Lang::En, 5) => "5 minutes".into(),
        (Lang::En, 10) => "10 minutes".into(),
        (Lang::En, 30) => "30 minutes".into(),
        (Lang::En, 60) => "1 hour".into(),
        (Lang::En, m) => format!("{m} minutes"),
    }
}

pub fn px_left(px: u32) -> String {
    match current() {
        Lang::Ru => format!("{px} px влево"),
        Lang::Uk => format!("{px} px ліворуч"),
        Lang::De => format!("{px} px nach links"),
        Lang::Es => format!("{px} px a la izquierda"),
        Lang::En => format!("{px} px to the left"),
    }
}

pub fn px_up(px: i32) -> String {
    match current() {
        Lang::Ru => format!("{px} px вверх"),
        Lang::Uk => format!("{px} px вгору"),
        Lang::De => format!("{px} px nach oben"),
        Lang::Es => format!("{px} px hacia arriba"),
        Lang::En => format!("{px} px up"),
    }
}

pub fn px_down(px: i32) -> String {
    match current() {
        Lang::Ru => format!("{px} px вниз"),
        Lang::Uk => format!("{px} px вниз"),
        Lang::De => format!("{px} px nach unten"),
        Lang::Es => format!("{px} px hacia abajo"),
        Lang::En => format!("{px} px down"),
    }
}

pub fn custom_offset(px: i32, key: &str) -> String {
    match current() {
        Lang::Ru => format!("Вручную ({px} px, {key} в реестре)"),
        Lang::Uk => format!("Вручну ({px} px, {key} у реєстрі)"),
        Lang::De => format!("Benutzerdefiniert ({px} px, {key} in der Registry)"),
        Lang::Es => format!("Personalizado ({px} px, {key} en el registro)"),
        Lang::En => format!("Custom ({px} px, {key} in the registry)"),
    }
}

pub fn only(label: &str) -> String {
    match current() {
        Lang::Ru => format!("Только {label}"),
        Lang::Uk => format!("Лише {label}"),
        Lang::De => format!("Nur {label}"),
        Lang::Es => format!("Solo {label}"),
        Lang::En => format!("{label} only"),
    }
}

pub fn display(n: &str) -> String {
    match current() {
        Lang::Ru => format!("Экран {n}"),
        Lang::Uk => format!("Екран {n}"),
        Lang::De => format!("Monitor {n}"),
        Lang::Es => format!("Pantalla {n}"),
        Lang::En => format!("Display {n}"),
    }
}

pub fn other_monitor() -> &'static str {
    match current() {
        Lang::Ru => "Другой монитор",
        Lang::Uk => "Інший монітор",
        Lang::De => "Anderer Monitor",
        Lang::Es => "Otro monitor",
        Lang::En => "Other monitor",
    }
}

pub fn side(side: &str) -> String {
    match (current(), side) {
        (Lang::Ru, "left") => "слева".into(),
        (Lang::Ru, "right") => "справа".into(),
        (Lang::Ru, "above") => "сверху".into(),
        (Lang::Ru, "below") => "снизу".into(),
        (Lang::Uk, "left") => "ліворуч".into(),
        (Lang::Uk, "right") => "праворуч".into(),
        (Lang::Uk, "above") => "зверху".into(),
        (Lang::Uk, "below") => "знизу".into(),
        (Lang::De, "left") => "links".into(),
        (Lang::De, "right") => "rechts".into(),
        (Lang::De, "above") => "oben".into(),
        (Lang::De, "below") => "unten".into(),
        (Lang::Es, "left") => "izquierda".into(),
        (Lang::Es, "right") => "derecha".into(),
        (Lang::Es, "above") => "arriba".into(),
        (Lang::Es, "below") => "abajo".into(),
        (_, other) => other.into(),
    }
}

pub fn up_to_date(current_version: &str, latest: &str) -> String {
    match current() {
        Lang::Ru => format!("Обновлений нет.\n\nУ вас последняя версия ({current_version}).\nПоследний релиз на GitHub: {latest}."),
        Lang::Uk => format!("Оновлень немає.\n\nУ вас остання версія ({current_version}).\nОстанній реліз на GitHub: {latest}."),
        Lang::De => format!("Keine neuen Updates.\n\nSie haben die neueste Version ({current_version}).\nNeueste Version auf GitHub: {latest}."),
        Lang::Es => format!("No hay actualizaciones nuevas.\n\nTiene la última versión ({current_version}).\nÚltima versión en GitHub: {latest}."),
        Lang::En => format!("No new updates.\n\nYou have the latest version ({current_version}).\nLatest release on GitHub: {latest}."),
    }
}

pub fn check_failed(error: &str, repo: &str) -> String {
    match current() {
        Lang::Ru => format!("Не удалось проверить обновления:\n{error}\n\nНовые версии также на GitHub:\nhttps://github.com/{repo}/releases"),
        Lang::Uk => format!("Не вдалося перевірити оновлення:\n{error}\n\nНові версії також на GitHub:\nhttps://github.com/{repo}/releases"),
        Lang::De => format!("Updates konnten nicht geprüft werden:\n{error}\n\nNeue Versionen auch auf GitHub:\nhttps://github.com/{repo}/releases"),
        Lang::Es => format!("No se pudieron buscar actualizaciones:\n{error}\n\nLas versiones nuevas también están en GitHub:\nhttps://github.com/{repo}/releases"),
        Lang::En => format!("Could not check for updates:\n{error}\n\nNew versions are also on GitHub:\nhttps://github.com/{repo}/releases"),
    }
}

pub fn update_available(from: &str, to: &str) -> String {
    match current() {
        Lang::Ru => format!(
            "Доступно обновление:\n\n        {from}  ->  {to}\n\nОбновить сейчас?\n\nУстановщик скачивается с GitHub, проверяется по SHA-256 и запускается; настройки и автозапуск сохраняются."
        ),
        Lang::Uk => format!(
            "Доступне оновлення:\n\n        {from}  ->  {to}\n\nОновити зараз?\n\nІнсталятор завантажується з GitHub, перевіряється за SHA-256 і запускається; налаштування та автозапуск зберігаються."
        ),
        Lang::De => format!(
            "Ein Update ist verfügbar:\n\n        {from}  ->  {to}\n\nJetzt aktualisieren?\n\nDas Setup wird von GitHub geladen, per SHA-256 geprüft und gestartet; Einstellungen und Autostart bleiben erhalten."
        ),
        Lang::Es => format!(
            "Hay una actualización disponible:\n\n        {from}  ->  {to}\n\n¿Actualizar ahora?\n\nEl instalador se descarga de GitHub, se comprueba con SHA-256 y se inicia; la configuración y el inicio automático se conservan."
        ),
        Lang::En => format!(
            "A new update is available:\n\n        {from}  ->  {to}\n\nDo you want to update now?\n\nThe setup is downloaded from GitHub, checked against the release's SHA-256 checksum and started; it keeps your settings and autostart."
        ),
    }
}

pub fn could_not_start_setup(error: &str, path: &str) -> String {
    match current() {
        Lang::Ru => format!("Не удалось запустить установщик:\n{error}\n\n{path}"),
        Lang::Uk => format!("Не вдалося запустити інсталятор:\n{error}\n\n{path}"),
        Lang::De => format!("Setup konnte nicht gestartet werden:\n{error}\n\n{path}"),
        Lang::Es => format!("No se pudo iniciar el instalador:\n{error}\n\n{path}"),
        Lang::En => format!("Could not start the setup:\n{error}\n\n{path}"),
    }
}

pub fn could_not_download(error: &str) -> String {
    match current() {
        Lang::Ru => format!("Не удалось скачать обновление:\n{error}"),
        Lang::Uk => format!("Не вдалося завантажити оновлення:\n{error}"),
        Lang::De => format!("Das Update konnte nicht geladen werden:\n{error}"),
        Lang::Es => format!("No se pudo descargar la actualización:\n{error}"),
        Lang::En => format!("The update could not be downloaded:\n{error}"),
    }
}

pub fn update_finished(from: &str, to: &str) -> String {
    match current() {
        Lang::Ru => format!("Обновление установлено.\n\nBatteryHub обновлён:  {from}  ->  {to}\n\nНастройки и автозапуск сохранены."),
        Lang::Uk => format!("Оновлення встановлено.\n\nBatteryHub оновлено:  {from}  ->  {to}\n\nНалаштування та автозапуск збережено."),
        Lang::De => format!("Update installiert.\n\nBatteryHub wurde aktualisiert:  {from}  ->  {to}\n\nEinstellungen und Autostart bleiben erhalten."),
        Lang::Es => format!("Actualización instalada.\n\nBatteryHub se actualizó:  {from}  ->  {to}\n\nLa configuración y el inicio automático se conservaron."),
        Lang::En => format!("Update finished.\n\nBatteryHub was updated:  {from}  ->  {to}\n\nYour settings and autostart were kept."),
    }
}

pub fn auto_update_on() -> &'static str {
    match current() {
        Lang::Ru => "Автопроверка обновлений включена.\n\nBatteryHub ищет новую версию только при запуске (при входе в Windows или когда вы запускаете его вручную), а не во время работы. Если версия найдена, он спрашивает, обновляться ли (или, при включённой опции \"Устанавливать обновления без запросов\", устанавливает её в фоне).",
        Lang::Uk => "Автоперевірка оновлень увімкнена.\n\nBatteryHub шукає нову версію лише під час запуску (під час входу у Windows або коли ви запускаєте його вручну), а не під час роботи. Якщо версію знайдено, він питає, чи оновлюватися (або, з увімкненим параметром \"Встановлювати оновлення без запитів\", встановлює її у фоні).",
        Lang::De => "Die automatische Updateprüfung ist an.\n\nBatteryHub sucht nur beim Start nach einer neuen Version (bei der Windows-Anmeldung oder wenn Sie es manuell starten), nicht während des Betriebs. Wird eine gefunden, fragt es nach dem Update (oder installiert es im Hintergrund, wenn \"Updates ohne Nachfrage installieren\" an ist).",
        Lang::Es => "La búsqueda automática de actualizaciones está activada.\n\nBatteryHub busca una versión nueva solo al iniciarse (al entrar en Windows o al abrirlo manualmente), no mientras se ejecuta. Si encuentra una, pregunta si actualizar (o, con \"Instalar actualizaciones sin preguntar\", la instala en segundo plano).",
        Lang::En => "Automatic update check is on.\n\nBatteryHub looks for a new version only when it starts (at sign-in or when you start it), not while it runs. When there is one, it asks you whether to update (or, with \"Install updates silently\", installs it in the background).",
    }
}

pub fn silent_update_on() -> &'static str {
    match current() {
        Lang::Ru => "Тихие обновления включены.\n\nКогда BatteryHub запускается и находит новую версию, он скачивает её с GitHub, проверяет SHA-256 и устанавливает в фоне, без вопросов и окон. Настройки и автозапуск сохраняются.",
        Lang::Uk => "Тихі оновлення увімкнені.\n\nКоли BatteryHub запускається і знаходить нову версію, він завантажує її з GitHub, перевіряє SHA-256 і встановлює у фоні, без запитань і вікон. Налаштування та автозапуск зберігаються.",
        Lang::De => "Stille Updates sind an.\n\nWenn BatteryHub startet und eine neue Version findet, lädt es sie von GitHub, prüft die SHA-256-Summe und installiert sie im Hintergrund, ohne Nachfrage und ohne Fenster. Einstellungen und Autostart bleiben erhalten.",
        Lang::Es => "Las actualizaciones silenciosas están activadas.\n\nCuando BatteryHub se inicia y encuentra una versión nueva, la descarga de GitHub, comprueba su SHA-256 y la instala en segundo plano, sin preguntas ni ventanas. La configuración y el inicio automático se conservan.",
        Lang::En => "Silent updates are on.\n\nWhen BatteryHub starts and finds a new version, it downloads it from GitHub, checks its SHA-256 checksum and installs it in the background, without asking and without showing anything. Your settings and autostart are kept.",
    }
}
