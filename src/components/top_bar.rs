// components/top_bar.rs
use crate::router::{Route, Router};

/// 顶部栏组件（相当于 `components/TopBar.vue`）
///
/// 包含：文件菜单 + 路由导航 + 主题切换
pub fn render(ui: &mut egui::Ui, router: &mut Router) {
    egui::Panel::top("top_panel").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            // —— 文件菜单（web 端不显示）——
            let is_web = cfg!(target_arch = "wasm32");
            if !is_web {
                ui.menu_button("文件", |ui| {
                    if ui.button("退出").clicked() {
                        ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.add_space(16.0);
            }

            // —— 路由导航（遍历所有路由，高亮当前页）——
            for &route in Route::ALL {
                let selected = router.current == route;
                if ui.selectable_label(selected, route.title()).clicked() {
                    router.navigate(route);
                }
            }

            ui.add_space(16.0);

            // —— 主题切换 ——
            egui::widgets::global_theme_preference_buttons(ui);
        });
    });
}