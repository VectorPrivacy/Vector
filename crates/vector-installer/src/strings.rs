//! Everything the installer says, per language. The app has its own packs; the installer must
//! speak before any of them exist, so its few lines are compiled in. `{}` marks a value.

pub struct Strings {
    /// The language's own name, as the picker lists it.
    pub name: &'static str,
    pub setup: &'static str,
    pub welcome: &'static str,
    pub sub: &'static str,
    pub motto: &'static str,
    pub sub_end: &'static str,
    pub f1: &'static str,
    pub f1s: &'static str,
    pub f2: &'static str,
    pub f2s: &'static str,
    pub f3: &'static str,
    pub f3s: &'static str,
    pub per_user: &'static str,
    pub folder: &'static str,
    pub choose_folder: &'static str,
    pub space: &'static str,
    pub customise: &'static str,
    pub hide: &'static str,
    pub desktop: &'static str,
    pub startup: &'static str,
    pub install: &'static str,

    pub installing: &'static str,
    pub updating: &'static str,
    pub repairing: &'static str,
    pub removing: &'static str,
    pub of_size: &'static str,
    pub step_verify: &'static str,
    pub step_close: &'static str,
    pub step_copy: &'static str,
    pub step_shortcuts: &'static str,
    pub step_links: &'static str,
    pub step_notify: &'static str,
    pub step_images: &'static str,
    pub step_unlink: &'static str,
    pub step_remove_app: &'static str,
    pub step_remove_data: &'static str,
    pub verified: &'static str,
    pub tip_kicker: &'static str,
    pub tips: [(&'static str, &'static str); 5],
    pub tip_prev: &'static str,
    pub tip_next: &'static str,

    pub done: &'static str,
    pub updated: &'static str,
    pub repaired: &'static str,
    pub removed: &'static str,
    pub done_sub: &'static str,
    pub removed_keep: &'static str,
    pub removed_wipe: &'static str,
    pub first_steps: &'static str,
    pub s1: &'static str,
    pub s2: &'static str,
    pub s3: &'static str,
    pub launch: &'static str,
    pub finish: &'static str,
    pub open: &'static str,
    pub close: &'static str,

    pub found: &'static str,
    pub found_newer: &'static str,
    pub found_sub: &'static str,
    pub update: &'static str,
    pub update_sub: &'static str,
    pub repair: &'static str,
    pub repair_sub: &'static str,
    pub uninstall: &'static str,
    pub uninstall_sub: &'static str,

    pub repair_title: &'static str,
    pub repair_intro: &'static str,
    pub repair_go: &'static str,
    pub fixes: [(&'static str, &'static str); 4],
    pub reset_caches: &'static str,
    pub reset_sub: &'static str,
    pub back: &'static str,

    pub uninstall_title: &'static str,
    pub remove_intro: &'static str,
    pub keep_data: &'static str,
    pub keep_sub: &'static str,
    pub keep_sub_sized: &'static str,
    pub wipe_data: &'static str,
    pub wipe_sub: &'static str,
    pub wipe_warn: &'static str,

    pub running_title: &'static str,
    pub running_sub: &'static str,
    pub running_go: &'static str,
    pub cancel: &'static str,

    pub failed: &'static str,
    pub failed_sub: &'static str,
    pub retry: &'static str,
    pub tampered: &'static str,
    pub tampered_sub: &'static str,
    pub download: &'static str,
    /// The setup file's splash, while it unpacks Vector and then while setup's window opens.
    pub unpacking: &'static str,
    pub opening: &'static str,
    pub language: &'static str,
    pub minimise: &'static str,
}

pub const EN: Strings = Strings {
    name: "English",
    setup: "Vector Setup",
    welcome: "Welcome to Vector",
    sub: "A new era of messaging, with ",
    motto: "Privacy by Principle",
    sub_end: ".",
    f1: "Private by Default",
    f1s: "Encrypted end to end, every message, every call.",
    f2: "No Phone Number",
    f2s: "Start in seconds. No number, no email.",
    f3: "Play Together",
    f3s: "Games, calls and communities, all in one place.",
    per_user: "Installs just for you. No admin password needed.",
    folder: "Install to",
    choose_folder: "Choose where to install Vector",
    space: "Needs about {} MB",
    customise: "Customise",
    hide: "Hide options",
    desktop: "Desktop shortcut",
    startup: "Open Vector when I start my PC",
    install: "Install",

    installing: "Installing Vector",
    updating: "Updating Vector",
    repairing: "Repairing Vector",
    removing: "Removing Vector",
    of_size: "{} MB of {} MB",
    step_verify: "Checking the installer is genuine",
    step_close: "Closing Vector",
    step_copy: "Copying Vector",
    step_shortcuts: "Adding shortcuts",
    step_links: "Making Vector links open here",
    step_notify: "Setting up notifications",
    step_images: "Clearing saved images",
    step_unlink: "Removing shortcuts and links",
    step_remove_app: "Removing the app",
    step_remove_data: "Deleting your chats from this PC",
    verified: "Verified: this installer is genuine and untouched",
    tip_kicker: "GOOD TO KNOW",
    tips: [
        ("Game on the go", "Multiplayer games live right in your chats. Start one and friends jump straight in."),
        ("Bring your people", "Share your Vector link and friends can message you straight away."),
        ("Calls are private too", "Voice and video calls are protected just like your messages."),
        ("Make it yours", "Themes, wallpapers and notification sounds are all in Settings."),
        ("Back up your account", "Save your recovery key from Settings, so you can always get back in."),
    ],
    tip_prev: "Previous tip",
    tip_next: "Next tip",

    done: "Vector is ready",
    updated: "Vector is up to date",
    repaired: "Vector is fixed",
    removed: "Vector has been removed",
    done_sub: "All set.",
    removed_keep: "Your chats are still on this PC if you come back.",
    removed_wipe: "Nothing of Vector is left on this PC.",
    first_steps: "YOUR FIRST MINUTE",
    s1: "Create your account with a username and avatar.",
    s2: "For extra privacy, set a PIN or password so only you can open Vector.",
    s3: "Add a friend or join a community, and start chatting.",
    launch: "Open Vector now",
    finish: "Finish",
    open: "Open Vector",
    close: "Close",

    found: "Vector is already installed",
    found_newer: "A newer Vector is already installed",
    found_sub: "You have version {}",
    update: "Update",
    update_sub: "Upgrade to the latest version.",
    repair: "Repair",
    repair_sub: "Fix Vector if it will not open or something is missing.",
    uninstall: "Uninstall",
    uninstall_sub: "Remove Vector from this PC.",

    repair_title: "Repair Vector",
    repair_intro: "Fixes anything that is broken or missing.",
    repair_go: "Repair",
    fixes: [
        ("The Vector app", "Replaced if it is missing or damaged."),
        ("Shortcuts", "Start menu and desktop shortcuts put back."),
        ("Vector links", "Invite and profile links open Vector again."),
        ("Notifications", "New messages pop up again, and you can reply from them."),
    ],
    reset_caches: "Also clear saved images",
    reset_sub: "Frees space. Pictures download again when you need them.",
    back: "Back",

    uninstall_title: "Uninstall Vector",
    remove_intro: "What should happen to your chats on this PC?",
    keep_data: "Keep my chats",
    keep_sub: "Your chat history stays on this PC, ready if you install Vector again.",
    keep_sub_sized: "Your chat history stays on this PC ({}), ready if you install Vector again.",
    wipe_data: "Delete everything",
    wipe_sub: "Chats, photos and accounts are removed from this PC.",
    wipe_warn: "Make sure you have saved your recovery key. Without it, accounts deleted here cannot be brought back, by anyone.",

    running_title: "Vector is open",
    running_sub: "Vector needs to close first. Your chats are saved.",
    running_go: "Close Vector and continue",
    cancel: "Cancel",

    failed: "Something went wrong",
    failed_sub: "Try again, and if it keeps happening, let us know.",
    retry: "Try again",
    tampered: "This installer has been changed",
    tampered_sub: "It does not match the one we released, so it will not install. Download Vector again from vectorapp.io.",
    download: "Go to vectorapp.io",
    unpacking: "Unpacking Vector…",
    opening: "Opening setup…",
    language: "Language",
    minimise: "Minimise",
};

pub const DE: Strings = Strings {
    name: "Deutsch",
    setup: "Vector Setup",
    welcome: "Willkommen bei Vector",
    sub: "Eine neue Ära für Messenger: ",
    motto: "Privatsphäre aus Prinzip",
    sub_end: ".",
    f1: "Von Haus aus privat",
    f1s: "Jede Nachricht und jeder Anruf ist Ende-zu-Ende-verschlüsselt.",
    f2: "Ohne Telefonnummer",
    f2s: "In Sekunden startklar. Keine Nummer, keine E-Mail.",
    f3: "Gemeinsam spielen",
    f3s: "Spiele, Anrufe und Communitys an einem Ort.",
    per_user: "Wird nur für dich installiert. Kein Admin-Passwort nötig.",
    folder: "Installieren nach",
    choose_folder: "Wähle, wo Vector installiert wird",
    space: "Braucht etwa {} MB",
    customise: "Anpassen",
    hide: "Optionen ausblenden",
    desktop: "Desktop-Verknüpfung",
    startup: "Vector beim Start des PCs öffnen",
    install: "Installieren",

    installing: "Vector wird installiert",
    updating: "Vector wird aktualisiert",
    repairing: "Vector wird repariert",
    removing: "Vector wird entfernt",
    of_size: "{} MB von {} MB",
    step_verify: "Echtheit des Installers wird geprüft",
    step_close: "Vector wird geschlossen",
    step_copy: "Vector wird kopiert",
    step_shortcuts: "Verknüpfungen werden angelegt",
    step_links: "Vector-Links werden eingerichtet",
    step_notify: "Benachrichtigungen werden eingerichtet",
    step_images: "Gespeicherte Bilder werden gelöscht",
    step_unlink: "Verknüpfungen und Links werden entfernt",
    step_remove_app: "Die App wird entfernt",
    step_remove_data: "Deine Chats werden von diesem PC gelöscht",
    verified: "Geprüft: Dieser Installer ist echt und unverändert",
    tip_kicker: "GUT ZU WISSEN",
    tips: [
        ("Spielen, wo du gerade bist", "Mehrspieler-Spiele laufen direkt in deinen Chats. Starte eins, und deine Freunde sind sofort dabei."),
        ("Hol deine Leute dazu", "Teile deinen Vector-Link, und deine Freunde können dir sofort schreiben."),
        ("Auch Anrufe sind privat", "Sprach- und Videoanrufe sind genauso geschützt wie deine Nachrichten."),
        ("Ganz nach deinem Geschmack", "Designs, Hintergrundbilder und Benachrichtigungstöne findest du in den Einstellungen."),
        ("Sichere dein Konto", "Sichere deine Wiederherstellungsphrase in den Einstellungen, dann kommst du immer wieder rein."),
    ],
    tip_prev: "Vorheriger Tipp",
    tip_next: "Nächster Tipp",

    done: "Vector ist bereit",
    updated: "Vector ist auf dem neuesten Stand",
    repaired: "Vector läuft wieder",
    removed: "Vector wurde entfernt",
    done_sub: "Alles erledigt.",
    removed_keep: "Deine Chats bleiben auf diesem PC, falls du zurückkommst.",
    removed_wipe: "Von Vector ist nichts mehr auf diesem PC.",
    first_steps: "DEINE ERSTE MINUTE",
    s1: "Erstelle dein Konto mit Benutzername und Profilbild.",
    s2: "Für mehr Privatsphäre: Lege eine PIN oder ein Passwort fest, damit nur du Vector öffnen kannst.",
    s3: "Füge Freunde hinzu oder tritt einer Community bei, und schon kann’s losgehen.",
    launch: "Vector jetzt öffnen",
    finish: "Fertig",
    open: "Vector öffnen",
    close: "Schließen",

    found: "Vector ist schon installiert",
    found_newer: "Eine neuere Version von Vector ist schon installiert",
    found_sub: "Du hast Version {}",
    update: "Aktualisieren",
    update_sub: "Auf die neueste Version aktualisieren.",
    repair: "Reparieren",
    repair_sub: "Falls Vector nicht startet oder etwas fehlt.",
    uninstall: "Deinstallieren",
    uninstall_sub: "Vector von diesem PC entfernen.",

    repair_title: "Vector reparieren",
    repair_intro: "Bringt alles in Ordnung, was kaputt ist oder fehlt.",
    repair_go: "Reparieren",
    fixes: [
        ("Die Vector-App", "Wird ersetzt, wenn sie fehlt oder beschädigt ist."),
        ("Verknüpfungen", "Vector ist wieder im Startmenü und auf dem Desktop."),
        ("Vector-Links", "Einladungs- und Profillinks öffnen sich wieder in Vector."),
        ("Benachrichtigungen", "Neue Nachrichten werden wieder angezeigt, und du kannst direkt darauf antworten."),
    ],
    reset_caches: "Auch gespeicherte Bilder löschen",
    reset_sub: "Schafft Platz. Bei Bedarf werden die Bilder neu heruntergeladen.",
    back: "Zurück",

    uninstall_title: "Vector deinstallieren",
    remove_intro: "Was soll mit deinen Chats auf diesem PC passieren?",
    keep_data: "Chats behalten",
    keep_sub: "Dein Chatverlauf bleibt auf diesem PC, falls du Vector wieder installierst.",
    keep_sub_sized: "Dein Chatverlauf bleibt auf diesem PC ({}), falls du Vector wieder installierst.",
    wipe_data: "Alles löschen",
    wipe_sub: "Chats, Fotos und Konten werden von diesem PC entfernt.",
    wipe_warn: "Sichere vorher unbedingt deine Wiederherstellungsphrase. Ohne sie kann niemand ein hier gelöschtes Konto zurückholen.",

    running_title: "Vector ist geöffnet",
    running_sub: "Vector muss dafür erst geschlossen werden. Deine Chats sind gespeichert.",
    running_go: "Vector schließen und fortfahren",
    cancel: "Abbrechen",

    failed: "Da ist etwas schiefgelaufen",
    failed_sub: "Versuche es noch einmal. Klappt es immer wieder nicht, sag uns Bescheid.",
    retry: "Erneut versuchen",
    tampered: "Dieser Installer wurde verändert",
    tampered_sub: "Er ist nicht mehr das Original von uns, deshalb wird nichts installiert. Lade Vector noch einmal von vectorapp.io herunter.",
    download: "Zu vectorapp.io",
    unpacking: "Vector wird entpackt…",
    opening: "Setup wird geöffnet…",
    language: "Sprache",
    minimise: "Minimieren",
};

pub const ES: Strings = Strings {
    name: "Español",
    setup: "Instalador de Vector",
    welcome: "Te damos la bienvenida a Vector",
    sub: "Una nueva era de la mensajería, con ",
    motto: "la privacidad por principio",
    sub_end: ".",
    f1: "Privado por defecto",
    f1s: "Cada mensaje y cada llamada, cifrados de extremo a extremo.",
    f2: "Sin número de teléfono",
    f2s: "Empieza en segundos, sin dar tu número ni tu correo.",
    f3: "Juega con los tuyos",
    f3s: "Juegos, llamadas y comunidades en un solo sitio.",
    per_user: "Se instala solo para ti. Sin contraseña de administrador.",
    folder: "Instalar en",
    choose_folder: "Elige dónde instalar Vector",
    space: "Necesita unos {} MB",
    customise: "Personalizar",
    hide: "Ocultar opciones",
    desktop: "Acceso directo en el escritorio",
    startup: "Abrir Vector al encender el PC",
    install: "Instalar",

    installing: "Instalando Vector",
    updating: "Actualizando Vector",
    repairing: "Reparando Vector",
    removing: "Desinstalando Vector",
    of_size: "{} MB de {} MB",
    step_verify: "Comprobando que el instalador es auténtico",
    step_close: "Cerrando Vector",
    step_copy: "Copiando Vector",
    step_shortcuts: "Añadiendo accesos directos",
    step_links: "Haciendo que los enlaces de Vector se abran aquí",
    step_notify: "Preparando las notificaciones",
    step_images: "Borrando las imágenes guardadas",
    step_unlink: "Quitando accesos directos y enlaces",
    step_remove_app: "Quitando la app",
    step_remove_data: "Borrando tus chats de este PC",
    verified: "Comprobado: este instalador es auténtico y está intacto",
    tip_kicker: "BUENO ES SABERLO",
    tips: [
        ("Juega donde quieras", "Los juegos multijugador están en tus propios chats. Empieza uno y tus amigos se unen al momento."),
        ("Trae a tu gente", "Comparte tu enlace de Vector y tus amigos podrán escribirte al instante."),
        ("Las llamadas también son privadas", "Las llamadas de voz y vídeo están tan protegidas como tus mensajes."),
        ("Hazlo tuyo", "Temas, fondos y sonidos de notificación están en Ajustes."),
        ("Protege tu cuenta", "Guarda tu clave de recuperación desde Ajustes para poder volver a entrar siempre."),
    ],
    tip_prev: "Consejo anterior",
    tip_next: "Siguiente consejo",

    done: "Vector está listo",
    updated: "Vector está al día",
    repaired: "Vector está reparado",
    removed: "Vector se ha desinstalado",
    done_sub: "Todo listo.",
    removed_keep: "Tus chats siguen en este PC por si vuelves.",
    removed_wipe: "No queda nada de Vector en este PC.",
    first_steps: "TU PRIMER MINUTO",
    s1: "Crea tu cuenta con un nombre de usuario y un avatar.",
    s2: "Para más privacidad, pon un PIN o una contraseña para que solo tú puedas abrir Vector.",
    s3: "Añade a un amigo o únete a una comunidad, y empieza a chatear.",
    launch: "Abrir Vector ahora",
    finish: "Terminar",
    open: "Abrir Vector",
    close: "Cerrar",

    found: "Vector ya está instalado",
    found_newer: "Ya tienes una versión más nueva de Vector",
    found_sub: "Tienes la versión {}",
    update: "Actualizar",
    update_sub: "Actualiza a la última versión.",
    repair: "Reparar",
    repair_sub: "Arregla Vector si no se abre o falta algo.",
    uninstall: "Desinstalar",
    uninstall_sub: "Elimina Vector de este PC.",

    repair_title: "Reparar Vector",
    repair_intro: "Arregla lo que esté dañado o falte.",
    repair_go: "Reparar",
    fixes: [
        ("La app de Vector", "Se reemplaza si falta o está dañada."),
        ("Accesos directos", "Vuelven los del menú Inicio y del escritorio."),
        ("Enlaces de Vector", "Los enlaces de invitación y de perfil vuelven a abrir Vector."),
        ("Notificaciones", "Los mensajes nuevos vuelven a aparecer y puedes responder desde ellos."),
    ],
    reset_caches: "Borrar también las imágenes guardadas",
    reset_sub: "Libera espacio. Las fotos se descargan de nuevo cuando las necesites.",
    back: "Atrás",

    uninstall_title: "Desinstalar Vector",
    remove_intro: "¿Qué hacemos con tus chats en este PC?",
    keep_data: "Conservar mis chats",
    keep_sub: "Tu historial de chats se queda en este PC, listo por si vuelves a instalar Vector.",
    keep_sub_sized: "Tu historial de chats se queda en este PC ({}), listo por si vuelves a instalar Vector.",
    wipe_data: "Borrarlo todo",
    wipe_sub: "Se quitan de este PC los chats, las fotos y las cuentas.",
    wipe_warn: "Asegúrate de haber guardado tu clave de recuperación. Sin ella, nadie puede recuperar las cuentas que borres aquí.",

    running_title: "Vector está abierto",
    running_sub: "Vector tiene que cerrarse primero. Tus chats están guardados.",
    running_go: "Cerrar Vector y seguir",
    cancel: "Cancelar",

    failed: "Algo ha salido mal",
    failed_sub: "Inténtalo de nuevo y, si vuelve a pasar, avísanos.",
    retry: "Reintentar",
    tampered: "Este instalador ha sido modificado",
    tampered_sub: "No coincide con el que publicamos, así que no se instalará. Descarga Vector de nuevo desde vectorapp.io.",
    download: "Ir a vectorapp.io",
    unpacking: "Descomprimiendo Vector…",
    opening: "Abriendo el instalador…",
    language: "Idioma",
    minimise: "Minimizar",
};

/// The picker's order: English first, then the rest by the app's language list.
pub const ALL: &[(&str, &Strings)] = &[
    ("en", &EN),
    ("de", &DE),
    ("es", &ES),
    ("af", &crate::langs::af::S),
    ("ar", &crate::langs::ar::S),
    ("az", &crate::langs::az::S),
    ("be", &crate::langs::be::S),
    ("bg", &crate::langs::bg::S),
    ("bn", &crate::langs::bn::S),
    ("bs", &crate::langs::bs::S),
    ("ca", &crate::langs::ca::S),
    ("cs", &crate::langs::cs::S),
    ("cy", &crate::langs::cy::S),
    ("da", &crate::langs::da::S),
    ("el", &crate::langs::el::S),
    ("eo", &crate::langs::eo::S),
    ("es-419", &crate::langs::es_419::S),
    ("et", &crate::langs::et::S),
    ("eu", &crate::langs::eu::S),
    ("fa", &crate::langs::fa::S),
    ("fi", &crate::langs::fi::S),
    ("fr", &crate::langs::fr::S),
    ("fr-CA", &crate::langs::fr_ca::S),
    ("gl", &crate::langs::gl::S),
    ("gu", &crate::langs::gu::S),
    ("ha", &crate::langs::ha::S),
    ("he", &crate::langs::he::S),
    ("hi", &crate::langs::hi::S),
    ("hr", &crate::langs::hr::S),
    ("hu", &crate::langs::hu::S),
    ("id", &crate::langs::id::S),
    ("is", &crate::langs::is::S),
    ("it", &crate::langs::it::S),
    ("ja", &crate::langs::ja::S),
    ("jv", &crate::langs::jv::S),
    ("kn", &crate::langs::kn::S),
    ("ko", &crate::langs::ko::S),
    ("lt", &crate::langs::lt::S),
    ("lv", &crate::langs::lv::S),
    ("mk", &crate::langs::mk::S),
    ("ml", &crate::langs::ml::S),
    ("mr", &crate::langs::mr::S),
    ("ms", &crate::langs::ms::S),
    ("my", &crate::langs::my::S),
    ("nb", &crate::langs::nb::S),
    ("ne", &crate::langs::ne::S),
    ("nl", &crate::langs::nl::S),
    ("nn", &crate::langs::nn::S),
    ("pa", &crate::langs::pa::S),
    ("pl", &crate::langs::pl::S),
    ("pt", &crate::langs::pt::S),
    ("pt-BR", &crate::langs::pt_br::S),
    ("ro", &crate::langs::ro::S),
    ("ru", &crate::langs::ru::S),
    ("sk", &crate::langs::sk::S),
    ("sl", &crate::langs::sl::S),
    ("sq", &crate::langs::sq::S),
    ("sr", &crate::langs::sr::S),
    ("sr-Latn", &crate::langs::sr_latn::S),
    ("sv", &crate::langs::sv::S),
    ("sw", &crate::langs::sw::S),
    ("ta", &crate::langs::ta::S),
    ("te", &crate::langs::te::S),
    ("th", &crate::langs::th::S),
    ("tl", &crate::langs::tl::S),
    ("tr", &crate::langs::tr::S),
    ("uk", &crate::langs::uk::S),
    ("ur", &crate::langs::ur::S),
    ("vi", &crate::langs::vi::S),
    ("zh-Hans", &crate::langs::zh_hans::S),
    ("zh-Hant", &crate::langs::zh_hant::S),
];

/// The language for a BCP 47 tag such as `de-AT`, falling back to English.
pub fn for_locale(tag: &str) -> usize {
    let tag = tag.replace('_', "-").to_ascii_lowercase();
    let mut parts = tag.split('-');
    let primary = match parts.next().unwrap_or("") {
        "no" => "nb",
        "iw" => "he",
        "fil" => "tl",
        p => p,
    };
    let rest: Vec<&str> = parts.collect();
    let want = match primary {
        "zh" if rest.iter().any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo")) => "zh-Hant",
        "zh" => "zh-Hans",
        "pt" if rest.first() == Some(&"br") => "pt-BR",
        "es" if rest.iter().any(|p| !matches!(*p, "es" | "ea" | "ic" | "gq" | "ph" | "latn")) => "es-419",
        "fr" if rest.contains(&"ca") => "fr-CA",
        "sr" if rest.contains(&"latn") => "sr-Latn",
        p => p,
    };
    ALL.iter().position(|(code, _)| code.eq_ignore_ascii_case(want)).unwrap_or(0)
}

/// Whether a language reads right to left.
pub fn is_rtl(code: &str) -> bool {
    matches!(code, "ar" | "fa" | "he" | "ur")
}

/// Digits in the language's own script: Arabic-Indic for Arabic, Persian ones for Persian and Urdu,
/// Devanagari for Nepali.
pub fn native_digits(code: &str, text: String) -> String {
    let zero = match code {
        "ar" => '\u{660}',
        "fa" | "ur" => '\u{6f0}',
        "ne" => '\u{966}',
        _ => return text,
    };
    text.chars().map(|ch| ch.to_digit(10).and_then(|d| char::from_u32(zero as u32 + d)).unwrap_or(ch)).collect()
}

/// Fills each `{}` in turn.
pub fn fill(template: &str, values: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut values = values.iter();
    let mut rest = template;
    while let Some(i) = rest.find("{}") {
        out.push_str(&rest[..i]);
        out.push_str(values.next().copied().unwrap_or(""));
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_pick_their_language() {
        assert_eq!(ALL[for_locale("de-AT")].0, "de");
        assert_eq!(ALL[for_locale("es_419")].0, "es-419");
        assert_eq!(ALL[for_locale("es-MX")].0, "es-419");
        assert_eq!(ALL[for_locale("es-ES")].0, "es");
        assert_eq!(ALL[for_locale("es")].0, "es");
        assert_eq!(ALL[for_locale("fr_CA")].0, "fr-CA");
        assert_eq!(ALL[for_locale("fr-BE")].0, "fr");
        assert_eq!(ALL[for_locale("en-US")].0, "en");
        assert_eq!(ALL[for_locale("xx")].0, "en");
        assert_eq!(ALL[for_locale("pt-BR")].0, "pt-BR");
        assert_eq!(ALL[for_locale("pt-PT")].0, "pt");
        assert_eq!(ALL[for_locale("zh-TW")].0, "zh-Hant");
        assert_eq!(ALL[for_locale("zh-CN")].0, "zh-Hans");
        assert_eq!(ALL[for_locale("no")].0, "nb");
        assert_eq!(ALL[for_locale("nn-NO")].0, "nn");
        assert_eq!(ALL[for_locale("sr-Latn-RS")].0, "sr-Latn");
        assert_eq!(ALL[for_locale("sr-RS")].0, "sr");
    }

    #[test]
    fn right_to_left_languages_are_the_four_with_that_script() {
        let rtl: Vec<&str> = ALL.iter().map(|(c, _)| *c).filter(|c| is_rtl(c)).collect();
        assert_eq!(rtl, ["ar", "fa", "he", "ur"]);
        assert_eq!(native_digits("ar", "12 MB".into()), "\u{661}\u{662} MB");
        assert_eq!(native_digits("he", "12 MB".into()), "12 MB");
    }

    #[test]
    fn values_fill_in_order() {
        assert_eq!(fill("{} MB of {} MB", &["12", "118"]), "12 MB of 118 MB");
        assert_eq!(fill("no values", &[]), "no values");
    }

    #[test]
    fn every_template_takes_what_the_ui_passes() {
        for (_, s) in ALL {
            assert_eq!(s.space.matches("{}").count(), 1, "{}", s.name);
            assert_eq!(s.of_size.matches("{}").count(), 2, "{}", s.name);
            assert_eq!(s.found_sub.matches("{}").count(), 1, "{}", s.name);
            assert_eq!(s.keep_sub_sized.matches("{}").count(), 1, "{}", s.name);
            assert!(!s.name.is_empty() && !s.welcome.is_empty() && !s.tips.iter().any(|t| t.0.is_empty()), "{}", s.name);
        }
    }
}
