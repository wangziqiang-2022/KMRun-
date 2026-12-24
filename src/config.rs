use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub ui: UiConfig,
    pub hotkey: HotkeyConfig,
    pub tray: TrayConfig,
    pub menu: MenuConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub skin: String,
    pub transparent: bool,
    pub opacity: f32,
    pub hide_taskbar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    pub enabled: bool,
    pub trigger: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TrayConfig {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MenuConfig {
    pub folders: Vec<String>,
    pub programs: Vec<ProgramEntry>,
    pub clsid_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramEntry {
    pub name: String,
    pub path: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ui: UiConfig::default(),
            hotkey: HotkeyConfig::default(),
            tray: TrayConfig::default(),
            menu: MenuConfig::default(),
        }
    }
}
impl Default for UiConfig {
    fn default() -> Self {
        Self { skin: "default".into(), transparent: true, opacity: 0.95, hide_taskbar: true }
    }
}
impl Default for HotkeyConfig {
    fn default() -> Self {
        Self { enabled: true, trigger: "MouseMiddle".into() }
    }
}
impl Default for TrayConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}
impl Default for MenuConfig {
    fn default() -> Self {
        Self {
            folders: vec![
                "C:\\Windows".into(),
                "C:\\Users".into(),
                "D:\\".into(),
            ],
            programs: vec![
                ProgramEntry { name: "记事本".into(), path: "notepad.exe".into() },
                ProgramEntry { name: "计算器".into(), path: "calc.exe".into() },
            ],
            clsid_enabled: true,
        }
    }
}

pub fn config_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("kmrun.toml")))
        .unwrap_or_else(|| PathBuf::from("kmrun.toml"))
}

pub fn load_or_create() -> anyhow::Result<Config> {
    let path = config_path();
    if !path.exists() {
        let cfg = Config::default();
        std::fs::write(&path, toml::to_string_pretty(&cfg)?)?;
        return Ok(cfg);
    }
    let text = std::fs::read_to_string(&path)?;
    Ok(toml::from_str(&text)?)
}