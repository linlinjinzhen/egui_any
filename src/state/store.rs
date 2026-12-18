// state/store.rs
use serde::{Deserialize, Serialize};

/// 全局应用状态
///
/// 相当于 Vue 的 Pinia / Vuex。
/// - 所有页面共享这一份数据
/// - 可序列化，用于应用关闭时持久化
/// - `#[serde(default)]`：将来加字段时，老存档会自动补默认值
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    /// 首页文本框内容
    pub label: String,

    /// 计数器页面的值（不参与序列化，重启后恢复默认）
    #[serde(skip)]
    pub value: f32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            label: "Hello World!".to_owned(),
            value: 2.7,
        }
    }
}