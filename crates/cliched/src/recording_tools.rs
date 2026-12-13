use tokio::process::Command;

const GSTREAMER_PACKAGE: &str = "gstreamer";
const ELEMENT_PACKAGES: [(&str, &str); 10] = [
    ("pipewiresrc", "gst-plugin-pipewire"),
    ("videoconvert", "gst-plugins-base"),
    ("videoscale", "gst-plugins-base"),
    ("x264enc", "gst-plugins-ugly"),
    ("mp4mux", "gst-plugins-good"),
    ("pulsesrc", "gst-plugins-good"),
    ("audioconvert", "gst-plugins-base"),
    ("audioresample", "gst-plugins-base"),
    ("audiomixer", "gst-plugins-base"),
    ("avenc_aac", "gst-libav"),
];

enum ElementCheck {
    Present,
    Missing,
    NoGstreamer,
}

async fn check_element(element: &str) -> ElementCheck {
    match Command::new("gst-inspect-1.0")
        .args(["--exists", element])
        .status()
        .await
    {
        Ok(status) if status.success() => ElementCheck::Present,
        Ok(_) => ElementCheck::Missing,
        Err(_) => ElementCheck::NoGstreamer,
    }
}

fn unique(packages: impl Iterator<Item = &'static str>) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();
    for package in packages {
        if !unique.iter().any(|known| known == package) {
            unique.push(package.to_owned());
        }
    }
    unique
}

pub async fn find_missing_recording_packages() -> Vec<String> {
    let mut missing = Vec::new();
    for (element, package) in ELEMENT_PACKAGES {
        match check_element(element).await {
            ElementCheck::Present => {}
            ElementCheck::Missing => missing.push(package),
            ElementCheck::NoGstreamer => {
                return unique(
                    std::iter::once(GSTREAMER_PACKAGE)
                        .chain(ELEMENT_PACKAGES.iter().map(|(_, package)| *package)),
                );
            }
        }
    }
    unique(missing.into_iter())
}
