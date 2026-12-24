#![windows_subsystem = "windows"]
mod actions;
mod config;
mod hotkey;
mod menu;
mod present;
mod tray;

use config::Config;
use hotkey::{HotkeyState, TriggerEvent};
use menu::ActionKind;
use tray::{TrayEvent, TrayState};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct KmrunApp {
    cfg: Arc<Mutex<Config>>,
    hotkey: HotkeyState,
    tray: TrayState,
    visible: bool,
    watcher: Option<notify::RecommendedWatcher>,
}

impl KmrunApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);

        let cfg = config::load_or_create().unwrap_or_default();
        let cfg = Arc::new(Mutex::new(cfg));

        let trigger = cfg.lock().unwrap().hotkey.trigger.clone();
        let hotkey = hotkey::setup(&trigger);

        let tray_enabled = cfg.lock().unwrap().tray.enabled;
        let tray = tray::setup(tray_enabled);

        // 热重载 watcher
        let watcher = start_watcher(cfg.clone());

        Self { cfg, hotkey, tray, visible: false, watcher }
    }

    fn show_menu(&mut self, ctx: &egui::Context) {
        // 获取全局鼠标位置
        let (x, y) = cursor_pos();
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x as f32, y as f32)));
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.visible = true;
    }

    fn hide_menu(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        self.visible = false;
    }
}

impl eframe::App for KmrunApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 轮询热键
        while self.hotkey.rx.try_recv().is_ok() {
            self.show_menu(ctx);
        }

        // 轮询托盘
        while let Ok(ev) = self.tray.rx.try_recv() {
            match ev {
                TrayEvent::Quit => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        // 失焦隐藏
        if self.visible {
            let focused = ctx.input(|i| i.viewport().focused);
            if focused == Some(false) {
                self.hide_menu(ctx);
            }
        }

        // 渲染菜单
        if self.visible {
            let cfg = self.cfg.lock().unwrap().clone();
            let skin = menu::skin_for(&cfg.ui.skin, cfg.ui.opacity);
            let mut clicked: Option<ActionKind> = None;

            egui::CentralPanel::default()
                .frame(
                    egui::Frame::none()
                        .fill(skin.bg)
                        .stroke(egui::Stroke::new(1.0_f32, skin.border))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(8.0),
                )
                .show(ctx, |ui| {
                    clicked = menu::draw_menu(ui, &cfg);
                });

            if let Some(action) = clicked {
                match action {
                    ActionKind::Folder(p) => actions::open_folder(&p),
                    ActionKind::Program(p) => actions::launch_program(&p),
                    ActionKind::Clsid(c) => actions::open_clsid(&c),
                    ActionKind::Quit => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                self.hide_menu(ctx);
            }
        }

        // 保持轮询
        ctx.request_repaint_after(Duration::from_millis(80));
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for path in ["C:\\Windows\\Fonts\\simhei.ttf", "C:\\Windows\\Fonts\\msyh.ttc"] {
        if let Ok(data) = std::fs::read(path) {
            fonts.font_data.insert("cjk".into(), egui::FontData::from_owned(data));
            fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "cjk".into());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

fn cursor_pos() -> (i32, i32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    (p.x, p.y)
}

fn start_watcher(cfg: Arc<Mutex<Config>>) -> Option<notify::RecommendedWatcher> {
    use notify::{Watcher, RecursiveMode, Event};
    let path = config::config_path();
    let parent = path.parent()?.to_path_buf();
    let (tx, rx) = crossbeam_channel::unbounded::<()>();
    let mut watcher = notify::recommended_watcher(move |res: Result<Event, _>| {
        if res.is_ok() { let _ = tx.send(()); }
    }).ok()?;
    watcher.watch(&parent, RecursiveMode::NonRecursive).ok()?;

    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            // 去抖
            std::thread::sleep(Duration::from_millis(250));
            while rx.try_recv().is_ok() {}
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(new_cfg) = toml::from_str::<Config>(&text) {
                    *cfg.lock().unwrap() = new_cfg;
                }
            }
        }
    });
    Some(watcher)
}

fn main() -> eframe::Result<()> {
    let cfg = config::load_or_create().unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: present::viewport_builder(&cfg),
        ..Default::default()
    };
    eframe::run_native(
        "KMRun",
        options,
        Box::new(|cc| Ok(Box::new(KmrunApp::new(cc)))),
    )
}
