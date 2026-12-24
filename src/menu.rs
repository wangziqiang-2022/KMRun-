use crate::actions;
use crate::config::Config;
use egui::{Color32, Frame, Rounding, Stroke};

pub struct MenuAction {
    pub kind: ActionKind,
}

#[derive(Clone)]
pub enum ActionKind {
    Folder(String),
    Program(String),
    Clsid(String),
    Quit,
}

pub struct Skin {
    pub bg: Color32,
    pub border: Color32,
    pub text: Color32,
    pub hover: Color32,
}

pub fn skin_for(name: &str, opacity: f32) -> Skin {
    let a = (opacity.clamp(0.0, 1.0) * 255.0) as u8;
    match name {
        "dark" => Skin {
            bg: Color32::from_rgba_unmultiplied(30, 30, 34, a),
            border: Color32::from_rgba_unmultiplied(80, 80, 90, a),
            text: Color32::from_rgb(230, 230, 230),
            hover: Color32::from_rgba_unmultiplied(70, 70, 80, a),
        },
        _ => Skin {
            bg: Color32::from_rgba_unmultiplied(245, 245, 245, a),
            border: Color32::from_rgba_unmultiplied(200, 200, 200, a),
            text: Color32::from_rgb(30, 30, 30),
            hover: Color32::from_rgba_unmultiplied(220, 230, 245, a),
        },
    }
}

/// 返回被点击的动作
pub fn draw_menu(ui: &mut egui::Ui, cfg: &Config) -> Option<ActionKind> {
    let skin = skin_for(&cfg.ui.skin, cfg.ui.opacity);
    let mut clicked = None;

    ui.visuals_mut().override_text_color = Some(skin.text);

    // 文件夹段
    for f in &cfg.menu.folders {
        if menu_item(ui, f, &skin) {
            clicked = Some(ActionKind::Folder(f.clone()));
        }
    }

    // CLSID 段（MVP 简化为固定几个）
    if cfg.menu.clsid_enabled {
        ui.separator();
        for (name, clsid) in [
            ("回收站", "{645FF040-5081-101B-9F08-00AA002F954E}"),
            ("控制面板", "{26EE0668-A00A-44D7-9371-BEB064C98683}"),
        ] {
            if menu_item(ui, name, &skin) {
                clicked = Some(ActionKind::Clsid(clsid.to_string()));
            }
        }
    }

    // 程序段
    ui.separator();
    for p in &cfg.menu.programs {
        if menu_item(ui, &p.name, &skin) {
            clicked = Some(ActionKind::Program(p.path.clone()));
        }
    }

    ui.separator();
    if menu_item(ui, "退出", &skin) {
        clicked = Some(ActionKind::Quit);
    }

    clicked
}

fn menu_item(ui: &mut egui::Ui, text: &str, skin: &Skin) -> bool {
    let resp = ui.add(
        egui::Button::new(text)
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(4.0)),
    );
    if resp.hovered() {
        // 悬停高亮
        let rect = resp.rect;
        ui.painter().rect_filled(rect, Rounding::same(4.0), skin.hover);
    }
    resp.clicked()
}