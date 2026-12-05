pub struct Texts {
    pub tray_capture: &'static str,
    pub tray_history: &'static str,
    pub tray_open_folder: &'static str,
    pub tray_open_videos: &'static str,
    pub tray_launch_at_login: &'static str,
    pub tray_quit: &'static str,
    pub shortcut_name: &'static str,
    pub print_key_taken: &'static str,
    pub print_key_taken_hint: &'static str,
    pub capture_failed: &'static str,
}

const FRENCH: Texts = Texts {
    tray_capture: "Capturer une zone",
    tray_history: "Historique",
    tray_open_folder: "Ouvrir les captures",
    tray_open_videos: "Ouvrir les vidéos",
    tray_launch_at_login: "Lancer à l'ouverture de session",
    tray_quit: "Quitter",
    shortcut_name: "Capturer une zone",
    print_key_taken: "La touche Impr est déjà prise",
    print_key_taken_hint: "Une autre app la garde pour elle. Tu peux choisir un autre raccourci dans les réglages KDE, rubrique Raccourcis.",
    capture_failed: "La capture a échoué",
};

const ENGLISH: Texts = Texts {
    tray_capture: "Capture a region",
    tray_history: "History",
    tray_open_folder: "Open captures",
    tray_open_videos: "Open videos",
    tray_launch_at_login: "Start at login",
    tray_quit: "Quit",
    shortcut_name: "Capture a region",
    print_key_taken: "The Print key is already taken",
    print_key_taken_hint: "Another app is holding on to it. You can pick another shortcut in the KDE settings, under Shortcuts.",
    capture_failed: "Capture failed",
};

fn system_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

pub fn texts() -> &'static Texts {
    if system_locale().starts_with("fr") {
        &FRENCH
    } else {
        &ENGLISH
    }
}
