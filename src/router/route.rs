#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Counter,
    About,
}

impl Route {
    /// 所有路由（顶部导航栏遍历用）
    pub const ALL: &'static [Route] = &[Route::Home, Route::Counter, Route::About];

    /// 与 ALL 顺序一一对应
    const TITLES: &'static [&'static str] = &["首页", "计数器", "关于"];

    /// 每个路由的中文标题
    pub fn title(&self) -> &'static str {
        Self::TITLES[*self as usize]
    }
}