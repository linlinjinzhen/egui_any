#![warn(clippy::all, rust_2018_idioms)]

// 应用壳
mod app;
// 全局状态（相当于 Pinia）
mod state;
// 路由（相当于 vue-router）
mod router;
// 页面（相当于 views/*.vue）
mod pages;
// 通用组件（相当于 components/*.vue）
mod components;

pub use app::TemplateApp;