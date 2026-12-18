// router/mod.rs
use crate::pages;
use crate::state::AppState;

pub mod route;
pub use route::Route;

/// 路由器
///
/// 相当于 vue-router 实例：记录当前路由、历史栈，
/// 并根据当前路由决定渲染哪个页面。
pub struct Router {
    /// 当前路由
    pub current: Route,

    /// 历史栈（"后退"功能用）
    pub history: Vec<Route>,

    /// 页面切换次数（演示状态共享）
    pub navigate_count: u32,
}

impl Default for Router {
    fn default() -> Self {
        Self {
            current: Route::Home,
            history: Vec::new(),
            navigate_count: 0,
        }
    }
}

impl Router {
    /// 跳转到某个路由（等价于 `router.push`）
    pub fn navigate(&mut self, route: Route) {
        if self.current != route {
            self.history.push(self.current);
            self.current = route;
            self.navigate_count += 1;
        }
    }

    /// 后退（等价于 `router.back`）
    pub fn back(&mut self) {
        if let Some(prev) = self.history.pop() {
            self.current = prev;
            self.navigate_count += 1;
        }
    }

    /// 根据当前路由渲染对应页面
    ///
    /// 这是"路由出口"（对应 `<router-view />`）：
    /// 页面函数签名统一为 `render(ui, state, router)`，
    /// 页面内部可以修改 state 也可以调用 router 跳转。
    pub fn render(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        match self.current {
            Route::Home => pages::home::render(ui, state, self),
            Route::Counter => pages::counter::render(ui, state, self),
            Route::About => pages::about::render(ui, state, self),
        }
    }
}