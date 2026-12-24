//! 透明窗口的呈现层。
//! Win10+：走 eframe/egui 的 with_transparent(true) + DWM 合成。
//! Win7：最终需要 WS_EX_LAYERED + UpdateLayeredWindow 提交预乘 Alpha 位图。
//!       MVP 先让透明配置在 Win10+ 生效；Win7 分支留出接口和注释，后续实现位图提交。

use egui::ViewportBuilder;

pub fn viewport_builder(cfg: &crate::config::Config) -> ViewportBuilder {
    let mut vb = ViewportBuilder::default()
        .with_decorations(false)
        .with_visible(false)
        .with_inner_size([280.0, 360.0])
        .with_taskbar(!cfg.ui.hide_taskbar)
        .with_always_on_top();

    #[cfg(feature = "win10plus")]
    {
        vb = vb.with_transparent(cfg.ui.transparent);
    }

    #[cfg(feature = "win7")]
    {
        // Win7 上 eframe 的透明路径会退化。真正的不降级实现需要：
        // 1. 用 WS_EX_LAYERED 创建窗口
        // 2. 每帧把 egui 渲染结果读回 CPU 位图
        // 3. 用 UpdateLayeredWindow 提交
        // 这里先保持窗口可创建，透明由后续 layered 模块接管。
        vb = vb.with_transparent(false);
    }

    vb
}