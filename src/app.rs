use serde::{Deserialize, Serialize};

use crate::components;
use crate::router::Router;
use crate::state::AppState;

/// 应用壳
///
/// 对应 Vue 的 `App.vue`：
/// - 持有全局 state 和 router
/// - 负责组装：顶部栏 + 路由出口 + 底部栏
/// - 负责持久化（save / load）
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateApp {
    /// 全局状态（会被持久化）
    pub state: AppState,

    /// 路由器（纯 UI 状态，不持久化）
    #[serde(skip)]
    pub router: Router,
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            state: AppState::default(),
            router: Router::default(),
        }
    }
}

impl TemplateApp {
    /// 启动时调用一次，从存档恢复上次状态
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for TemplateApp {
    /// 关闭时保存状态
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// 每帧渲染（相当于 Vue 的 render 函数）
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // ① 顶部栏（文件菜单 + 路由导航 + 主题）
        components::top_bar::render(ui, &mut self.router);

        // ② 中央内容区（路由出口 + 底部信息）
        egui::CentralPanel::default().show(ui, |ui| {
            // —— 路由出口：根据当前路由渲染对应页面 ——
            self.router.render(ui, &mut self.state);

            // —— 底部栏 ——
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                components::footer::render(ui);
                egui::warn_if_debug_build(ui);
            });
        });
    }
}