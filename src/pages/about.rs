// pages/about.rs
use crate::router::Router;
use crate::state::AppState;

/// 关于页
pub fn render(ui: &mut egui::Ui, _state: &mut AppState, router: &mut Router) {
    ui.heading("关于");
    ui.separator();

    ui.label("这是一个模仿 Vue 架构的 egui 示例应用。");
    ui.add_space(4.0);
    ui.label("目录分层：state / router / pages / components，");
    ui.label("分别对应 Pinia / vue-router / views / components。");

    ui.add_space(12.0);
    ui.add(egui::github_link_file!(
        "https://github.com/emilk/eframe_template/blob/main/",
        "查看源代码"
    ));

    ui.add_space(12.0);
    if ui.button("⬅ 后退").clicked() {
        router.back();
    }
}