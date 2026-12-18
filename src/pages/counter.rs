// pages/counter.rs
use crate::router::{Route, Router};
use crate::state::AppState;

/// 计数器页
pub fn render(ui: &mut egui::Ui, state: &mut AppState, router: &mut Router) {
    ui.heading("计数器");
    ui.separator();

    // 滑块绑定到全局状态
    ui.add(egui::Slider::new(&mut state.value, 0.0..=10.0).text("值"));

    ui.horizontal(|ui| {
        if ui.button("+1").clicked() {
            state.value += 1.0;
        }
        if ui.button("-1").clicked() {
            state.value -= 1.0;
        }
        if ui.button("重置").clicked() {
            state.value = 0.0;
        }
    });

    ui.add_space(8.0);
    ui.label(format!("当前值：{:.1}", state.value));

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        if ui.button("⬅ 后退").clicked() {
            router.back();
        }
        if ui.button("🏠 回首页").clicked() {
            router.navigate(Route::Home);
        }
    });
}