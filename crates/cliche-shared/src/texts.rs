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
    pub capture_copied: &'static str,
    pub capture_also_in: fn(&str) -> String,
    pub text_copied: &'static str,
    pub no_text_found: &'static str,
    pub no_text_found_hint: &'static str,
    pub text_reading_failed: &'static str,
    pub missing_tool: fn(&str, &str) -> String,
    pub missing_reading_languages: fn(&[String]) -> String,
    pub unreadable_helper_answer: &'static str,
    pub copy: &'static str,
    pub copy_text: &'static str,
    pub blur: &'static str,
    pub cancel: &'static str,
    pub key_enter: &'static str,
    pub key_escape: &'static str,
    pub aim_hint: &'static str,
    pub whole_screen: &'static str,
    pub cancel_hint: &'static str,
    pub blur_hint: &'static str,
    pub remove_last_blur: &'static str,
    pub finish_blur: &'static str,
    pub searching_personal_info: &'static str,
    pub personal_info_blurred: fn(usize) -> String,
    pub personal_info_failed: &'static str,
    pub tray_stop_recording: &'static str,
    pub tray_recording_tooltip: &'static str,
    pub record: &'static str,
    pub key_print: &'static str,
    pub recording_stop_hint: &'static str,
    pub recording_started: &'static str,
    pub recording_started_hint: &'static str,
    pub recording_saved: &'static str,
    pub recording_also_in: fn(&str) -> String,
    pub recording_failed: &'static str,
    pub recording_stopped_early: &'static str,
    pub recording_needs_packages: fn(&[String]) -> String,
    pub recording_screen_unknown: &'static str,
    pub recording_area_too_small: &'static str,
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
    capture_copied: "Capture copiée",
    capture_also_in: |folder| format!("Tu la retrouves aussi dans {folder}."),
    text_copied: "Texte copié",
    no_text_found: "Aucun texte trouvé",
    no_text_found_hint: "Essaie avec une zone plus large ou un texte plus net.",
    text_reading_failed: "La lecture du texte a échoué",
    missing_tool: |tool, package| format!("{tool} est introuvable, installe le paquet {package}"),
    missing_reading_languages: |packages| {
        format!(
            "Il manque des langues à Tesseract, installe {}",
            packages.join(" et ")
        )
    },
    unreadable_helper_answer: "Réponse illisible du helper de capture",
    copy: "Copier",
    copy_text: "Copier le texte",
    blur: "Flouter",
    cancel: "Annuler",
    key_enter: "Entrée",
    key_escape: "Échap",
    aim_hint: "Glisse pour choisir une zone, ou clique sur une fenêtre",
    whole_screen: "tout l'écran",
    cancel_hint: "annuler",
    blur_hint: "Glisse sur ce que tu veux flouter",
    remove_last_blur: "retirer le dernier",
    finish_blur: "terminer",
    searching_personal_info: "Recherche des infos perso…",
    personal_info_blurred: |count| match count {
        0 => "Aucune info perso repérée".to_owned(),
        1 => "1 info perso floutée".to_owned(),
        _ => format!("{count} infos perso floutées"),
    },
    personal_info_failed: "Impossible de chercher les infos perso",
    tray_stop_recording: "Arrêter l'enregistrement",
    tray_recording_tooltip: "cliché, enregistrement en cours",
    record: "Filmer",
    key_print: "Impr",
    recording_stop_hint: "pour arrêter",
    recording_started: "Ça tourne !",
    recording_started_hint: "Appuie sur Impr ou clique sur l'icône de cliché pour arrêter.",
    recording_saved: "Vidéo copiée",
    recording_also_in: |folder| {
        format!("Colle-la où tu veux, elle est aussi rangée dans {folder}.")
    },
    recording_failed: "L'enregistrement a échoué",
    recording_stopped_early: "L'enregistrement s'est arrêté tout seul, réessaie.",
    recording_needs_packages: |packages| {
        format!("Pour filmer l'écran, installe {}.", packages.join(", "))
    },
    recording_screen_unknown: "Impossible de savoir quel écran filmer, réessaie.",
    recording_area_too_small: "La zone est trop petite pour être filmée, prends-en une plus grande.",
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
    capture_copied: "Capture copied",
    capture_also_in: |folder| format!("It's also saved in {folder}."),
    text_copied: "Text copied",
    no_text_found: "No text found",
    no_text_found_hint: "Try a larger area or sharper text.",
    text_reading_failed: "Couldn't read the text",
    missing_tool: |tool, package| format!("{tool} can't be found, install the {package} package"),
    missing_reading_languages: |packages| {
        format!(
            "Tesseract is missing languages, install {}",
            packages.join(" and ")
        )
    },
    unreadable_helper_answer: "The capture helper sent back something unreadable",
    copy: "Copy",
    copy_text: "Copy text",
    blur: "Blur",
    cancel: "Cancel",
    key_enter: "Enter",
    key_escape: "Esc",
    aim_hint: "Drag to pick an area, or click a window",
    whole_screen: "whole screen",
    cancel_hint: "cancel",
    blur_hint: "Drag over whatever you want to hide",
    remove_last_blur: "remove the last one",
    finish_blur: "done",
    searching_personal_info: "Looking for personal details…",
    personal_info_blurred: |count| match count {
        0 => "No personal details spotted".to_owned(),
        1 => "Blurred 1 personal detail".to_owned(),
        _ => format!("Blurred {count} personal details"),
    },
    personal_info_failed: "Couldn't look for personal details",
    tray_stop_recording: "Stop recording",
    tray_recording_tooltip: "cliché, recording",
    record: "Record",
    key_print: "Print",
    recording_stop_hint: "to stop",
    recording_started: "Recording",
    recording_started_hint: "Press Print or click the cliché icon to stop.",
    recording_saved: "Video copied",
    recording_also_in: |folder| format!("Paste it anywhere, it's also saved in {folder}."),
    recording_failed: "Recording failed",
    recording_stopped_early: "The recording stopped on its own, try again.",
    recording_needs_packages: |packages| {
        format!("To record the screen, install {}.", packages.join(", "))
    },
    recording_screen_unknown: "Couldn't tell which screen to record, try again.",
    recording_area_too_small: "This area is too small to record, pick a bigger one.",
};

pub fn system_locales() -> Vec<String> {
    let mut locales: Vec<String> = std::env::var("LANGUAGE")
        .unwrap_or_default()
        .split(':')
        .map(str::to_owned)
        .collect();
    locales.extend(
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|name| std::env::var(name).ok()),
    );
    locales.retain(|locale| !locale.is_empty() && locale != "C" && locale != "POSIX");
    locales
}

pub fn texts() -> &'static Texts {
    let french = system_locales()
        .first()
        .is_some_and(|locale| locale.starts_with("fr"));
    if french { &FRENCH } else { &ENGLISH }
}
