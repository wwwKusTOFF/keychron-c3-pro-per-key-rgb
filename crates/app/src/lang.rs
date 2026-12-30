//! Язык интерфейса. Все строки программы лежат здесь: пропущенный перевод не соберётся.

use kb_device::Error;
use std::sync::atomic::{AtomicU8, Ordering};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    En,
    Es,
    Pl,
    Uk,
    Ru,
}

pub const ALL: [Lang; 5] = [Lang::En, Lang::Es, Lang::Pl, Lang::Uk, Lang::Ru];

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Подставляемая часть отмечена `{}`, для неё есть [`fill`].
pub struct Texts {
    pub searching: &'static str,
    pub connected: &'static str,
    pub no_link: &'static str,
    pub open: &'static str,
    pub power: &'static str,
    pub effect: &'static str,
    pub brightness: &'static str,
    pub save_backup: &'static str,
    pub open_backups: &'static str,
    pub startup: &'static str,
    pub language: &'static str,
    pub quit: &'static str,
    pub tip_searching: &'static str,
    pub tip_connected: &'static str,
    pub tip_no_link: &'static str,
    pub backup_none: &'static str,
    pub backup_saving: &'static str,
    pub backup_done: &'static str,
    pub backup_failed: &'static str,
    pub window_failed: &'static str,
    pub startup_failed: &'static str,
    pub no_home: &'static str,

    pub title: &'static str,
    pub tab_light: &'static str,
    pub tab_paint: &'static str,
    pub on: &'static str,
    pub own_colors: &'static str,
    pub color: &'static str,
    pub hue: &'static str,
    pub saturation: &'static str,
    pub speed: &'static str,
    pub rainbow_hint: &'static str,

    pub brush: &'static str,
    pub selection: &'static str,
    pub brush_first: &'static str,
    pub brush_hint: &'static str,
    pub paint_group: &'static str,
    pub react: &'static str,
    pub react_hint: &'static str,
    pub react_old: &'static str,
    pub heat_hint: &'static str,
    pub heat_blend: &'static str,
    pub heat_blend_hint: &'static str,
    pub heat_reset: &'static str,
    pub heat_old: &'static str,
    pub random: &'static str,
    pub range: &'static str,
    pub fade: &'static str,
    pub select: &'static str,
    pub nothing: &'static str,
    pub all: &'static str,
    pub letters: &'static str,
    pub digits: &'static str,
    pub arrows: &'static str,
    pub sides: &'static str,
    pub select_hint: &'static str,
    pub select_first: &'static str,
    pub selected_color: &'static str,
    pub palette: &'static str,
    pub pipette: &'static str,
    pub pipette_hint: &'static str,
    pub palette_add: &'static str,
    pub palette_remove: &'static str,
    pub undo: &'static str,
    pub paintings: &'static str,
    pub no_paintings: &'static str,
    pub delete: &'static str,
    pub delete_forever: &'static str,
    pub keep: &'static str,
    pub name: &'static str,
    pub save: &'static str,
    pub overwrite: &'static str,
    pub offline: &'static str,
    pub stock: &'static str,
    pub show: &'static str,
    pub shown: &'static str,
    pub key_space: &'static str,
    pub key_light: &'static str,

    pub paint_unread: &'static str,
    pub paint_damaged: &'static str,
    pub paint_stuck: &'static str,
    pub paint_unsaved: &'static str,

    pub not_found: &'static str,
    pub usb: &'static str,
    pub timeout: &'static str,
    pub unsupported: &'static str,
    pub bad_reply: &'static str,

    /// Красный, оранжевый, жёлтый, салатовый, зелёный, бирюзовый, голубой, синий,
    /// фиолетовый, розовый, белый, погасить.
    pub colors: [&'static str; 12],
    /// Нет, вспышка, волна, свечение, ряд, жар.
    pub reactions: [&'static str; 6],
    pub effects: [&'static str; 23],
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::Pl => "pl",
            Lang::Uk => "uk",
            Lang::Ru => "ru",
        }
    }

    /// Название на самом этом языке, чтобы его узнал каждый.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Pl => "Polski",
            Lang::Uk => "Українська",
            Lang::Ru => "Русский",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        ALL.into_iter().find(|l| l.code() == code)
    }

    /// Язык Windows, а если такого перевода нет, английский.
    pub fn system() -> Self {
        Self::from_windows(unsafe { GetUserDefaultUILanguage() })
    }

    fn from_windows(id: u16) -> Self {
        match id & 0x3ff {
            0x0a => Lang::Es,
            0x15 => Lang::Pl,
            0x19 => Lang::Ru,
            0x22 => Lang::Uk,
            _ => Lang::En,
        }
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Lang::En => &EN,
            Lang::Es => &ES,
            Lang::Pl => &PL,
            Lang::Uk => &UK,
            Lang::Ru => &RU,
        }
    }
}

pub fn current() -> Lang {
    ALL[CURRENT.load(Ordering::Relaxed) as usize]
}

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

/// Строки на выбранном языке.
pub fn t() -> &'static Texts {
    current().texts()
}

pub fn fill(template: &str, value: impl ToString) -> String {
    template.replacen("{}", &value.to_string(), 1)
}

pub fn error(e: &Error) -> String {
    let t = t();
    match e {
        Error::NotFound => t.not_found.into(),
        Error::Hid(e) => fill(t.usb, e),
        Error::Timeout => t.timeout.into(),
        Error::Unsupported => t.unsupported.into(),
        Error::BadReply(what) => fill(t.bad_reply, what),
    }
}

static EN: Texts = Texts {
    searching: "Looking for the keyboard…",
    connected: "Keychron C3 Pro connected (VIA {})",
    no_link: "No connection: {}",
    open: "Lighting settings…",
    power: "Lighting on",
    effect: "Effect",
    brightness: "Brightness",
    save_backup: "Back up keyboard settings",
    open_backups: "Open backup folder",
    startup: "Start with Windows",
    language: "Language",
    quit: "Exit",
    tip_searching: "Keychorn: looking for the keyboard",
    tip_connected: "Keychorn: keyboard connected",
    tip_no_link: "Keychorn: keyboard not connected",
    backup_none: "Backup: none made since launch",
    backup_saving: "Backup: saving…",
    backup_done: "Backup: {}",
    backup_failed: "Backup not saved: {}",
    window_failed: "Could not open the window: {}",
    startup_failed: "Could not change the startup setting: {}",
    no_home: "user folder not found",
    title: "Keychorn: lighting",
    tab_light: "Lighting",
    tab_paint: "Key colours",
    on: "On",
    own_colors: "My colours",
    color: "Colour",
    hue: "Hue",
    saturation: "Saturation",
    speed: "Speed",
    rainbow_hint: "Rainbow effects choose the hue themselves.",
    brush: "Brush",
    selection: "Selection",
    brush_first: "Choose a colour, then click the keys",
    brush_hint: "Drag: several keys. Right click: take a colour.",
    paint_group: "Paint:",
    react: "Key press",
    react_hint: "Click a key to see the reaction.",
    react_old: "Reactions need the new keychorn firmware.",
    heat_hint: "Left is a cold key, right is red-hot. Click a colour on the bar, then change it.",
    heat_blend: "Smooth from first to last",
    heat_blend_hint: "Keeps the end colours and fills in the three between them",
    heat_reset: "Original colours",
    heat_old: "Your own heat colours need the new keychorn firmware.",
    random: "A new colour for each press",
    range: "Range",
    fade: "Fade",
    select: "Select:",
    nothing: "None",
    all: "All",
    letters: "Letters",
    digits: "Digits",
    arrows: "Arrows",
    sides: "Sides",
    select_hint: "Shift or drag: area. Ctrl: add.",
    select_first: "Select some keys first",
    selected_color: "Colour of selected: {}",
    palette: "Preset colours",
    pipette: "Pick from key (I)",
    pipette_hint: "Click a key to take its colour. Esc: cancel.",
    palette_add: "Save colour",
    palette_remove: "Right click: remove from the palette",
    undo: "Undo (Ctrl+Z)",
    paintings: "My layouts",
    no_paintings: "None yet. Colour some keys and save them under a name.",
    delete: "Delete",
    delete_forever: "Delete for good",
    keep: "Keep",
    name: "Name",
    save: "Save",
    overwrite: "Overwrite",
    offline: "Keyboard not connected. The layout is kept on this computer.",
    stock: "The stock firmware cannot show your own colours.\nYou can prepare a layout now, it is kept on this computer.",
    show: "Show on keyboard",
    shown: "Changes appear on the keyboard right away.",
    key_space: "Space",
    key_light: "Light",
    paint_unread: "Could not read the layouts: {}",
    paint_damaged: "The layouts file is damaged and was set aside as paintings.bad",
    paint_stuck: "The layouts file is damaged: {}",
    paint_unsaved: "Layout not saved: {}",
    not_found: "keyboard not connected",
    usb: "USB error: {}",
    timeout: "the keyboard did not respond",
    unsupported: "the firmware does not support this command",
    bad_reply: "unexpected reply: {}",
    colors: [
        "Red",
        "Orange",
        "Yellow",
        "Lime",
        "Green",
        "Turquoise",
        "Light blue",
        "Blue",
        "Purple",
        "Pink",
        "White",
        "Off",
    ],
    reactions: ["Off", "Flash", "Wave", "Glow", "Row", "Heat"],
    effects: [
        "Off",
        "Solid colour",
        "Breathing",
        "Colour spiral",
        "Colour cycle",
        "Rainbow left to right",
        "Rainbow top to bottom",
        "Rainbow chevron",
        "Rainbow from centre",
        "Rainbow from two centres",
        "Pinwheel",
        "Spiral",
        "Dual beacon",
        "Rainbow beacon",
        "Coloured raindrops",
        "Pixel rain",
        "Heat map",
        "Digital rain",
        "Key response",
        "Wide response",
        "Cross response",
        "Splash",
        "Solid splash",
    ],
};

static ES: Texts = Texts {
    searching: "Buscando el teclado…",
    connected: "Keychron C3 Pro conectado (VIA {})",
    no_link: "Sin conexión: {}",
    open: "Ajustes de iluminación…",
    power: "Iluminación encendida",
    effect: "Efecto",
    brightness: "Brillo",
    save_backup: "Guardar copia de los ajustes",
    open_backups: "Abrir la carpeta de copias",
    startup: "Iniciar con Windows",
    language: "Idioma",
    quit: "Salir",
    tip_searching: "Keychorn: buscando el teclado",
    tip_connected: "Keychorn: teclado conectado",
    tip_no_link: "Keychorn: teclado no conectado",
    backup_none: "Copia: ninguna desde el inicio",
    backup_saving: "Copia: guardando…",
    backup_done: "Copia: {}",
    backup_failed: "Copia no guardada: {}",
    window_failed: "No se pudo abrir la ventana: {}",
    startup_failed: "No se pudo cambiar el inicio automático: {}",
    no_home: "no se encontró la carpeta del usuario",
    title: "Keychorn: iluminación",
    tab_light: "Iluminación",
    tab_paint: "Color de teclas",
    on: "Activa",
    own_colors: "Mis colores",
    color: "Color",
    hue: "Tono",
    saturation: "Saturación",
    speed: "Velocidad",
    rainbow_hint: "Los efectos arcoíris eligen el tono por sí mismos.",
    brush: "Pincel",
    selection: "Selección",
    brush_first: "Elige un color y haz clic en las teclas",
    brush_hint: "Arrastrar: varias. Clic derecho: tomar color.",
    paint_group: "Pintar:",
    react: "Pulsación",
    react_hint: "Haz clic en una tecla para ver la reacción.",
    react_old: "La reacción necesita el nuevo firmware keychorn.",
    heat_hint: "A la izquierda, tecla fría; a la derecha, al rojo. Haz clic en un color de la barra y cámbialo.",
    heat_blend: "Transición suave",
    heat_blend_hint: "Conserva los colores de los extremos y calcula los tres del medio",
    heat_reset: "Colores originales",
    heat_old: "Los colores del calor necesitan el nuevo firmware keychorn.",
    random: "Un color distinto en cada pulsación",
    range: "Alcance",
    fade: "Duración",
    select: "Elegir:",
    nothing: "Nada",
    all: "Todo",
    letters: "Letras",
    digits: "Números",
    arrows: "Flechas",
    sides: "Lados",
    select_hint: "Mayús o arrastrar: área. Ctrl: añadir.",
    select_first: "Primero selecciona teclas",
    selected_color: "Color de las seleccionadas: {}",
    palette: "Colores predefinidos",
    pipette: "Cuentagotas (I)",
    pipette_hint: "Haz clic en una tecla para tomar su color. Esc: cancelar.",
    palette_add: "Guardar color",
    palette_remove: "Clic derecho: quitar de la paleta",
    undo: "Deshacer (Ctrl+Z)",
    paintings: "Mis diseños",
    no_paintings: "Aún no hay. Colorea las teclas y guárdalas con un nombre.",
    delete: "Eliminar",
    delete_forever: "Eliminar del todo",
    keep: "Conservar",
    name: "Nombre",
    save: "Guardar",
    overwrite: "Sobrescribir",
    offline: "Teclado no conectado. El diseño se guarda en el ordenador.",
    stock: "El firmware de fábrica no puede mostrar tus colores.\nPuedes preparar un diseño: se guarda en el ordenador.",
    show: "Mostrar en el teclado",
    shown: "Los cambios se ven al instante en el teclado.",
    key_space: "Espacio",
    key_light: "Luz",
    paint_unread: "No se pudieron leer los diseños: {}",
    paint_damaged: "El archivo de diseños está dañado y se apartó como paintings.bad",
    paint_stuck: "El archivo de diseños está dañado: {}",
    paint_unsaved: "Diseño no guardado: {}",
    not_found: "el teclado no está conectado",
    usb: "error de USB: {}",
    timeout: "el teclado no respondió",
    unsupported: "el firmware no admite esta orden",
    bad_reply: "respuesta inesperada: {}",
    colors: [
        "Rojo", "Naranja", "Amarillo", "Lima", "Verde", "Turquesa", "Celeste", "Azul", "Violeta",
        "Rosa", "Blanco", "Apagar",
    ],
    reactions: ["No", "Destello", "Onda", "Brillo", "Fila", "Calor"],
    effects: [
        "Apagado",
        "Un solo color",
        "Respiración",
        "Espiral de color",
        "Cambio de color",
        "Arcoíris horizontal",
        "Arcoíris vertical",
        "Galón arcoíris",
        "Arcoíris desde el centro",
        "Arcoíris de dos centros",
        "Molinillo",
        "Espiral",
        "Faro doble",
        "Faro arcoíris",
        "Gotas de colores",
        "Lluvia de píxeles",
        "Mapa de calor",
        "Lluvia digital",
        "Respuesta de tecla",
        "Respuesta amplia",
        "Respuesta en cruz",
        "Salpicadura",
        "Salpicadura de un color",
    ],
};

static PL: Texts = Texts {
    searching: "Szukanie klawiatury…",
    connected: "Keychron C3 Pro podłączona (VIA {})",
    no_link: "Brak połączenia: {}",
    open: "Ustawienia podświetlenia…",
    power: "Podświetlenie włączone",
    effect: "Efekt",
    brightness: "Jasność",
    save_backup: "Zapisz kopię ustawień",
    open_backups: "Otwórz folder z kopiami",
    startup: "Uruchamiaj z systemem Windows",
    language: "Język",
    quit: "Zakończ",
    tip_searching: "Keychorn: szukanie klawiatury",
    tip_connected: "Keychorn: klawiatura podłączona",
    tip_no_link: "Keychorn: brak połączenia z klawiaturą",
    backup_none: "Kopia: brak od uruchomienia",
    backup_saving: "Kopia: zapisywanie…",
    backup_done: "Kopia: {}",
    backup_failed: "Nie zapisano kopii: {}",
    window_failed: "Nie udało się otworzyć okna: {}",
    startup_failed: "Nie udało się zmienić autostartu: {}",
    no_home: "nie znaleziono folderu użytkownika",
    title: "Keychorn: podświetlenie",
    tab_light: "Podświetlenie",
    tab_paint: "Kolory klawiszy",
    on: "Włączone",
    own_colors: "Własne kolory",
    color: "Kolor",
    hue: "Odcień",
    saturation: "Nasycenie",
    speed: "Szybkość",
    rainbow_hint: "Efekty tęczowe same dobierają odcień.",
    brush: "Pędzel",
    selection: "Zaznaczanie",
    brush_first: "Wybierz kolor i klikaj klawisze",
    brush_hint: "Przeciągnij: kilka. Prawy przycisk: pobierz kolor.",
    paint_group: "Pomaluj:",
    react: "Naciśnięcie",
    react_hint: "Kliknij klawisz, aby zobaczyć reakcję.",
    react_old: "Reakcja wymaga nowego firmware keychorn.",
    heat_hint: "Po lewej zimny klawisz, po prawej rozżarzony. Kliknij kolor na pasku i zmień go.",
    heat_blend: "Płynne przejście",
    heat_blend_hint: "Zostawia skrajne kolory i wylicza trzy pośrednie",
    heat_reset: "Kolory początkowe",
    heat_old: "Własne kolory żaru wymagają nowego firmware keychorn.",
    random: "Nowy kolor przy każdym naciśnięciu",
    range: "Zasięg",
    fade: "Zanikanie",
    select: "Zaznacz:",
    nothing: "Nic",
    all: "Wszystko",
    letters: "Litery",
    digits: "Cyfry",
    arrows: "Strzałki",
    sides: "Boki",
    select_hint: "Shift lub ramka: obszar. Ctrl: dodaj.",
    select_first: "Najpierw zaznacz klawisze",
    selected_color: "Kolor zaznaczonych: {}",
    palette: "Gotowe kolory",
    pipette: "Pipeta (I)",
    pipette_hint: "Kliknij klawisz, aby pobrać jego kolor. Esc: anuluj.",
    palette_add: "Zapisz kolor",
    palette_remove: "Prawy przycisk: usuń z palety",
    undo: "Cofnij (Ctrl+Z)",
    paintings: "Moje układy kolorów",
    no_paintings: "Jeszcze brak. Pokoloruj klawisze i zapisz pod nazwą.",
    delete: "Usuń",
    delete_forever: "Usuń na zawsze",
    keep: "Zostaw",
    name: "Nazwa",
    save: "Zapisz",
    overwrite: "Zastąp",
    offline: "Klawiatura niepodłączona. Kolory są zapisane na komputerze.",
    stock: "Fabryczne oprogramowanie nie pokaże własnych kolorów.\nMożesz je przygotować wcześniej, są zapisane na komputerze.",
    show: "Pokaż na klawiaturze",
    shown: "Zmiany od razu widać na klawiaturze.",
    key_space: "Spacja",
    key_light: "LED",
    paint_unread: "Nie udało się odczytać układów kolorów: {}",
    paint_damaged: "Plik układów kolorów jest uszkodzony, odłożono go jako paintings.bad",
    paint_stuck: "Plik układów kolorów jest uszkodzony: {}",
    paint_unsaved: "Nie zapisano układu kolorów: {}",
    not_found: "klawiatura niepodłączona",
    usb: "błąd USB: {}",
    timeout: "klawiatura nie odpowiedziała",
    unsupported: "oprogramowanie klawiatury nie obsługuje tego polecenia",
    bad_reply: "nieoczekiwana odpowiedź: {}",
    colors: [
        "Czerwony",
        "Pomarańczowy",
        "Żółty",
        "Limonkowy",
        "Zielony",
        "Turkusowy",
        "Błękitny",
        "Niebieski",
        "Fioletowy",
        "Różowy",
        "Biały",
        "Zgaś",
    ],
    reactions: ["Brak", "Błysk", "Fala", "Poświata", "Rząd", "Żar"],
    effects: [
        "Wyłączone",
        "Jeden kolor",
        "Oddychanie",
        "Kolorowa spirala",
        "Zmiana kolorów",
        "Tęcza od lewej do prawej",
        "Tęcza z góry na dół",
        "Tęczowy szewron",
        "Tęcza od środka",
        "Tęcza z dwóch środków",
        "Wiatraczek",
        "Spirala",
        "Podwójna latarnia",
        "Tęczowa latarnia",
        "Kolorowe krople",
        "Deszcz pikseli",
        "Mapa ciepła",
        "Cyfrowy deszcz",
        "Reakcja klawisza",
        "Szeroka reakcja",
        "Reakcja na krzyż",
        "Rozbryzg",
        "Rozbryzg w jednym kolorze",
    ],
};

static UK: Texts = Texts {
    searching: "Пошук клавіатури…",
    connected: "Keychron C3 Pro підключено (VIA {})",
    no_link: "Немає зв’язку: {}",
    open: "Налаштувати підсвічування…",
    power: "Підсвічування ввімкнено",
    effect: "Ефект",
    brightness: "Яскравість",
    save_backup: "Зберегти копію налаштувань",
    open_backups: "Відкрити папку з копіями",
    startup: "Запускати разом із Windows",
    language: "Мова",
    quit: "Вийти",
    tip_searching: "Keychorn: пошук клавіатури",
    tip_connected: "Keychorn: клавіатуру підключено",
    tip_no_link: "Keychorn: немає зв’язку з клавіатурою",
    backup_none: "Копія: від запуску не створювалася",
    backup_saving: "Копія: зберігається…",
    backup_done: "Копія: {}",
    backup_failed: "Копію не збережено: {}",
    window_failed: "Не вдалося відкрити вікно: {}",
    startup_failed: "Не вдалося змінити автозапуск: {}",
    no_home: "не знайдено папку користувача",
    title: "Keychorn: підсвічування",
    tab_light: "Підсвічування",
    tab_paint: "Колір клавіш",
    on: "Увімкнено",
    own_colors: "Власні кольори",
    color: "Колір",
    hue: "Відтінок",
    saturation: "Насиченість",
    speed: "Швидкість",
    rainbow_hint: "Веселкові ефекти самі обирають відтінок.",
    brush: "Пензель",
    selection: "Виділення",
    brush_first: "Виберіть колір і клацайте клавіші",
    brush_hint: "Протягнути: кілька. Права кнопка: взяти колір.",
    paint_group: "Зафарбувати:",
    react: "Натискання",
    react_hint: "Клацніть клавішу, щоб побачити реакцію.",
    react_old: "Для реакції потрібна нова прошивка keychorn.",
    heat_hint: "Ліворуч холодна клавіша, праворуч розжарена. Клацніть колір на смузі й змініть його.",
    heat_blend: "Плавний перехід",
    heat_blend_hint: "Залишає крайні кольори й підбирає три між ними",
    heat_reset: "Початкові кольори",
    heat_old: "Для своїх кольорів жару потрібна нова прошивка keychorn.",
    random: "Новий колір для кожного натискання",
    range: "Дальність",
    fade: "Згасання",
    select: "Виділити:",
    nothing: "Нічого",
    all: "Усе",
    letters: "Літери",
    digits: "Цифри",
    arrows: "Стрілки",
    sides: "Боки",
    select_hint: "Shift або рамка: область. Ctrl: додати.",
    select_first: "Спершу виділіть клавіші",
    selected_color: "Колір виділених: {}",
    palette: "Готові кольори",
    pipette: "Піпетка (I)",
    pipette_hint: "Клацніть клавішу, щоб узяти її колір. Esc: скасувати.",
    palette_add: "Зберегти колір",
    palette_remove: "Права кнопка: прибрати з палітри",
    undo: "Скасувати (Ctrl+Z)",
    paintings: "Мої розфарбування",
    no_paintings: "Поки немає. Розфарбуйте клавіші та збережіть під назвою.",
    delete: "Видалити",
    delete_forever: "Видалити назавжди",
    keep: "Залишити",
    name: "Назва",
    save: "Зберегти",
    overwrite: "Перезаписати",
    offline: "Клавіатуру не підключено. Кольори зберігаються на комп’ютері.",
    stock: "Заводська прошивка не покаже власні кольори.\nЇх можна підготувати заздалегідь, вони зберігаються на комп’ютері.",
    show: "Показати на клавіатурі",
    shown: "Кольори одразу видно на клавіатурі.",
    key_space: "Пробіл",
    key_light: "Світло",
    paint_unread: "Не вдалося прочитати розфарбування: {}",
    paint_damaged: "Файл розфарбувань пошкоджено, його відкладено як paintings.bad",
    paint_stuck: "Файл розфарбувань пошкоджено: {}",
    paint_unsaved: "Розфарбування не збережено: {}",
    not_found: "клавіатуру не підключено",
    usb: "помилка USB: {}",
    timeout: "клавіатура не відповіла",
    unsupported: "прошивка не підтримує цю команду",
    bad_reply: "неочікувана відповідь: {}",
    colors: [
        "Червоний",
        "Помаранчевий",
        "Жовтий",
        "Салатовий",
        "Зелений",
        "Бірюзовий",
        "Блакитний",
        "Синій",
        "Фіолетовий",
        "Рожевий",
        "Білий",
        "Погасити",
    ],
    reactions: ["Немає", "Спалах", "Хвиля", "Сяйво", "Ряд", "Жар"],
    effects: [
        "Вимкнено",
        "Один колір",
        "Дихання",
        "Кольорова спіраль",
        "Зміна кольору",
        "Веселка зліва направо",
        "Веселка згори вниз",
        "Веселковий шеврон",
        "Веселка від центру",
        "Веселка від двох центрів",
        "Вертушка",
        "Спіраль",
        "Подвійний маяк",
        "Веселковий маяк",
        "Кольорові краплі",
        "Піксельний дощ",
        "Теплова карта",
        "Цифровий дощ",
        "Відгук клавіші",
        "Широкий відгук",
        "Відгук хрестом",
        "Сплеск",
        "Одноколірний сплеск",
    ],
};

static RU: Texts = Texts {
    searching: "Поиск клавиатуры…",
    connected: "Keychron C3 Pro подключена (VIA {})",
    no_link: "Нет связи: {}",
    open: "Настроить подсветку…",
    power: "Подсветка включена",
    effect: "Эффект",
    brightness: "Яркость",
    save_backup: "Сохранить копию настроек",
    open_backups: "Открыть папку с копиями",
    startup: "Запускать вместе с Windows",
    language: "Язык",
    quit: "Выход",
    tip_searching: "Keychorn: поиск клавиатуры",
    tip_connected: "Keychorn: клавиатура подключена",
    tip_no_link: "Keychorn: нет связи с клавиатурой",
    backup_none: "Копия: в этом запуске не делалась",
    backup_saving: "Копия: сохраняется…",
    backup_done: "Копия: {}",
    backup_failed: "Копия не сохранена: {}",
    window_failed: "Не удалось открыть окно: {}",
    startup_failed: "Не удалось изменить автозапуск: {}",
    no_home: "не найдена папка пользователя",
    title: "Keychorn: подсветка",
    tab_light: "Подсветка",
    tab_paint: "Цвет клавиш",
    on: "Включена",
    own_colors: "Свои цвета",
    color: "Цвет",
    hue: "Оттенок",
    saturation: "Насыщенность",
    speed: "Скорость",
    rainbow_hint: "Радужные эффекты сами выбирают оттенок.",
    brush: "Кисть",
    selection: "Выделение",
    brush_first: "Выберите цвет и щёлкайте по клавишам",
    brush_hint: "Провести: несколько. Правая кнопка: взять цвет.",
    paint_group: "Закрасить:",
    react: "Нажатие",
    react_hint: "Щёлкните по клавише, чтобы увидеть реакцию.",
    react_old: "Для реакции нужна новая прошивка keychorn.",
    heat_hint: "Слева холодная клавиша, справа раскалённая. Щёлкните по цвету на полосе и измените его.",
    heat_blend: "Плавный переход",
    heat_blend_hint: "Оставляет крайние цвета и подбирает три между ними",
    heat_reset: "Исходные цвета",
    heat_old: "Для своих цветов жара нужна новая прошивка keychorn.",
    random: "Новый цвет на каждое нажатие",
    range: "Дальность",
    fade: "Затухание",
    select: "Выделить:",
    nothing: "Ничего",
    all: "Все",
    letters: "Буквы",
    digits: "Цифры",
    arrows: "Стрелки",
    sides: "Бока",
    select_hint: "Shift или рамка: область. Ctrl: добавить.",
    select_first: "Сначала выделите клавиши",
    selected_color: "Цвет выделенных: {}",
    palette: "Готовые цвета",
    pipette: "Пипетка (I)",
    pipette_hint: "Щёлкните по клавише, чтобы взять её цвет. Esc: отмена.",
    palette_add: "Сохранить цвет",
    palette_remove: "Правая кнопка: убрать из палитры",
    undo: "Отменить (Ctrl+Z)",
    paintings: "Мои раскраски",
    no_paintings: "Пока нет. Раскрасьте клавиши и сохраните под именем.",
    delete: "Удалить",
    delete_forever: "Удалить насовсем",
    keep: "Оставить",
    name: "Название",
    save: "Сохранить",
    overwrite: "Перезаписать",
    offline: "Клавиатура не подключена. Раскраска хранится на компьютере.",
    stock: "На заводской прошивке свои цвета не покажутся.\nИх можно подготовить заранее, они хранятся на компьютере.",
    show: "Показать на клавиатуре",
    shown: "Цвета сразу видны на клавиатуре.",
    key_space: "Пробел",
    key_light: "Свет",
    paint_unread: "Раскраски не прочитаны: {}",
    paint_damaged: "Файл раскрасок повреждён, он отложен как paintings.bad",
    paint_stuck: "Файл раскрасок повреждён: {}",
    paint_unsaved: "Раскраска не сохранена: {}",
    not_found: "клавиатура не подключена",
    usb: "ошибка USB: {}",
    timeout: "клавиатура не ответила",
    unsupported: "прошивка не поддерживает команду",
    bad_reply: "странный ответ: {}",
    colors: [
        "Красный",
        "Оранжевый",
        "Жёлтый",
        "Салатовый",
        "Зелёный",
        "Бирюзовый",
        "Голубой",
        "Синий",
        "Фиолетовый",
        "Розовый",
        "Белый",
        "Погасить",
    ],
    reactions: ["Нет", "Вспышка", "Волна", "Свечение", "Ряд", "Жар"],
    effects: kb_proto::EFFECTS,
};

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, FontId};

    #[test]
    fn picks_language() {
        for (id, lang) in [
            (0x0419, Lang::Ru),
            (0x0422, Lang::Uk),
            (0x0415, Lang::Pl),
            (0x0c0a, Lang::Es),
            (0x080a, Lang::Es),
            (0x0409, Lang::En),
            (0x0407, Lang::En),
        ] {
            assert_eq!(Lang::from_windows(id), lang, "{id:#x}");
        }
        for (i, lang) in ALL.into_iter().enumerate() {
            assert_eq!(lang as usize, i);
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("xx"), None);
    }

    /// Все буквы есть в шрифте, а подписи влезают в отведённые места.
    #[test]
    fn texts_fit_the_window() {
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        let width = |s: &str, size: f32| {
            ctx.fonts_mut(|f| {
                assert!(f.has_glyphs(&FontId::proportional(size), s), "{s}");
                let ink = egui::Color32::WHITE;
                f.layout_no_wrap(s.into(), FontId::proportional(size), ink)
                    .size()
                    .x
            })
        };
        for lang in ALL {
            let t = lang.texts();
            let check = |s: &str, size, limit| {
                let w = width(s, size);
                assert!(w <= limit, "{lang:?}: «{s}» {w} > {limit}");
            };
            width(lang.name(), 13.0);
            for s in t.effects.into_iter().chain([t.own_colors]) {
                check(s, 13.0, 196.0);
            }
            for s in [t.hue, t.saturation, t.brightness, t.speed] {
                check(s, 13.0, 100.0);
            }
            check(t.key_space, 12.0, 200.0);
            check(t.key_light, 12.0, 39.0);
            check(t.rainbow_hint, 13.0, 428.0);
            check(t.no_paintings, 13.0, 410.0);
            for line in t.stock.lines().chain([t.offline, t.shown]) {
                check(line, 13.0, 410.0);
            }
            // Вкладки, переключатель языка и галочка стоят в одной строке шириной 428.
            let header = width(t.tab_light, 18.0) + width(t.tab_paint, 18.0) + width(t.on, 13.0);
            assert!(header <= 292.0, "{lang:?}: заголовок {header}");
            // Кнопки выделения и подсказка: строка шириной 848.
            let buttons = [
                t.all, t.letters, t.digits, "F1–F12", "WASD", t.arrows, t.sides, t.nothing,
            ];
            let row: f32 = buttons.iter().map(|s| width(s, 13.0) + 16.0).sum();
            let row = row + width(t.select, 13.0) + width(t.select_hint, 13.0);
            assert!(row <= 848.0, "{lang:?}: строка выделения {row}");
            let row: f32 = buttons[..7].iter().map(|s| width(s, 13.0) + 24.0).sum();
            let row = row + width(t.paint_group, 13.0) + width(t.brush_hint, 13.0);
            assert!(row <= 848.0, "{lang:?}: строка кисти {row}");
            check(t.brush_first, 13.0, 420.0);
            for row in [&[t.brush, t.selection, t.react][..], &t.reactions] {
                let row: f32 = row.iter().map(|s| width(s, 13.0) + 24.0).sum();
                assert!(row <= 420.0, "{lang:?}: режимы {row}");
            }
            check(t.random, 13.0, 390.0);
            check(t.pipette_hint, 13.0, 848.0);
            let row = [t.pipette, t.palette_add, t.undo];
            let row: f32 = row.iter().map(|s| width(s, 13.0) + 24.0).sum();
            assert!(row <= 410.0, "{lang:?}: кнопки палитры {row}");
            check(t.react_old, 13.0, 410.0);
            check(t.heat_old, 13.0, 410.0);
            check(t.heat_hint, 13.0, 848.0);
            let row = width(t.heat_blend, 13.0) + width(t.heat_reset, 13.0) + 48.0;
            assert!(row <= 420.0, "{lang:?}: кнопки жара {row}");
            check(t.react_hint, 13.0, 848.0);
            for s in [t.range, t.fade] {
                check(s, 13.0, 100.0);
            }
        }
    }
}
