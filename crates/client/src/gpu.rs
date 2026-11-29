//! The graphics card, for the builders' `auto` option rules.
//!
//! Detected once (PowerShell on Windows, `lspci` elsewhere). The user can
//! also say which kind of card this PC has (Settings keep `gpu_override`),
//! and `OEDVI_GPU` (names separated by `;`) replaces the detection, for
//! tests and odd setups.

use std::sync::OnceLock;

use serde::Serialize;

use crate::settings::Settings;

/// A kind of card the user can pick when the detection is wrong, with a
/// typical name the `auto` rules are matched against.
#[derive(Debug, Clone, Serialize)]
pub struct GpuClass {
    pub id: &'static str,
    pub label: &'static str,
    pub sample: &'static str,
}

pub const CLASSES: &[GpuClass] = &[
    GpuClass { id: "rtx50", label: "NVIDIA GeForce RTX 50", sample: "NVIDIA GeForce RTX 5080" },
    GpuClass { id: "rtx40", label: "NVIDIA GeForce RTX 40", sample: "NVIDIA GeForce RTX 4070" },
    GpuClass { id: "rtx30", label: "NVIDIA GeForce RTX 30", sample: "NVIDIA GeForce RTX 3070" },
    GpuClass { id: "rtx20", label: "NVIDIA GeForce RTX 20", sample: "NVIDIA GeForce RTX 2070" },
    GpuClass { id: "gtx", label: "NVIDIA GeForce GTX", sample: "NVIDIA GeForce GTX 1080" },
    GpuClass { id: "amd", label: "AMD Radeon", sample: "AMD Radeon RX 7900 XTX" },
    GpuClass { id: "intel", label: "Intel Arc", sample: "Intel Arc A770" },
];

static DETECTED: OnceLock<Vec<String>> = OnceLock::new();

/// Names of the graphics cards of this PC (may be empty).
pub fn detected() -> &'static [String] {
    DETECTED.get_or_init(|| {
        if let Ok(v) = std::env::var("OEDVI_GPU") {
            return v.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        }
        detect()
    })
}

/// Starts the detection on another thread so that the first use finds it done.
pub fn warm_up() {
    std::thread::spawn(|| {
        detected();
    });
}

#[cfg(windows)]
fn detect() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", "(Get-CimInstance Win32_VideoController).Name"])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output();
    out.ok().map(|o| parse_names(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default()
}

#[cfg(not(windows))]
fn detect() -> Vec<String> {
    let out = std::process::Command::new("lspci").output();
    let text = out.ok().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    text.lines()
        .filter(|l| l.contains("VGA compatible") || l.contains("3D controller") || l.contains("Display controller"))
        .filter_map(|l| l.splitn(3, ": ").nth(2).or_else(|| l.split_once(": ").map(|x| x.1)))
        .map(|s| s.trim().to_string())
        .collect()
}

#[cfg(any(windows, test))]
fn parse_names(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
}

/// The card the rules look at: a discrete card before an integrated one.
pub fn best(names: &[String]) -> String {
    let score = |n: &str| {
        let n = n.to_ascii_lowercase();
        if n.contains("geforce") || n.contains("rtx") || n.contains("radeon rx") || n.contains(" arc") {
            2
        } else if n.contains("basic") || n.contains("remote") || n.contains("virtual") {
            0
        } else {
            1
        }
    };
    names.iter().max_by_key(|n| score(n)).cloned().unwrap_or_default()
}

/// What the `auto` rules are matched against: the kind the user chose, else
/// the best detected card.
pub fn effective(settings: &Settings) -> String {
    match settings.gpu_override.as_deref().and_then(|id| CLASSES.iter().find(|c| c.id == id)) {
        Some(c) => c.sample.to_string(),
        None => best(detected()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_discrete_card_beats_an_integrated_one() {
        let names = parse_names("AMD Radeon(TM) Graphics\r\nNVIDIA GeForce RTX 4070 Laptop GPU\r\n\r\n");
        assert_eq!(best(&names), "NVIDIA GeForce RTX 4070 Laptop GPU");
        assert_eq!(best(&[]), "");
        assert_eq!(
            best(&["Microsoft Basic Display Adapter".into(), "Intel(R) UHD Graphics".into()]),
            "Intel(R) UHD Graphics"
        );
    }

    #[test]
    fn the_chosen_kind_replaces_the_detection() {
        let s = Settings { gpu_override: Some("amd".into()), ..Settings::default() };
        assert!(effective(&s).contains("Radeon"));
        // An unknown kind falls back to the detection.
        let s = Settings { gpu_override: Some("nonsense".into()), ..Settings::default() };
        assert_eq!(effective(&s), best(detected()));
    }
}
