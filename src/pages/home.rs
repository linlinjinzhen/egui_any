// pages/home.rs
use crate::router::{Route, Router};
use crate::state::AppState;

/// 首页（相当于 `views/Home.vue`）
///
/// 页面就是纯函数：拿 ui 画东西，拿 state 读数据，
/// 拿 router 做导航。
pub fn render(ui: &mut egui::Ui, state: &mut AppState, router: &mut Router) {
    // 先拿到 ctx，并且把整体 UI 放大
    let ctx = ui.ctx().clone();
    apply_big_style(&ctx);

    // ═════════════════════════════════════════════════════════════════
    // 原有内容（保留）
    // ═════════════════════════════════════════════════════════════════
    ui.heading("首页");
    ui.separator();

    // 双向绑定到全局状态
    ui.horizontal(|ui| {
        ui.label("写点什么：");
        ui.text_edit_singleline(&mut state.label);
    });

    ui.add_space(8.0);

    // 展示当前 label（实时反映上面的输入）
    ui.label(format!("你输入的是：「{}」", state.label));

    ui.add_space(12.0);

    // 导航按钮
    ui.horizontal(|ui| {
        if ui.button("➡ 去计数器页面").clicked() {
            router.navigate(Route::Counter);
        }
        if ui.button("➡ 去关于页面").clicked() {
            router.navigate(Route::About);
        }
    });

    ui.add_space(8.0);
    ui.label(format!("已切换页面 {} 次", router.navigate_count));

    // ═════════════════════════════════════════════════════════════════
    // 组件大全（分类演示）
    // ═════════════════════════════════════════════════════════════════
    ui.separator();
    ui.heading("🧩 组件大全（分类演示）");
    ui.label("演示组件的状态存在 egui 的临时数据里，刷新不丢失，也不污染 AppState。");
    ui.add_space(8.0);

    egui::ScrollArea::vertical()
        .id_salt("home_components_scroll")
        .max_height(700.0)
        .show(ui, |ui| {
            demo_text(ui);
            demo_text_input(ui, &ctx);
            demo_number_input(ui, &ctx);
            demo_buttons(ui, &ctx);
            demo_selection(ui, &ctx);
            demo_progress(ui, &ctx);
            demo_table(ui, &ctx); // 📋 新增：表格
            demo_layout(ui, &ctx);
            demo_containers(ui, &ctx);
            demo_menu(ui, &ctx);
            demo_misc(ui, &ctx);
        });
}

// =====================================================================
// 全局放大样式（字号、间距、控件高度都调大）
// =====================================================================
fn apply_big_style(ctx: &egui::Context) {
    use egui::{FontFamily, FontId, TextStyle};

    ctx.all_styles_mut(|style| {
        // 字号整体放大
        style
            .text_styles
            .insert(TextStyle::Small, FontId::new(15.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(18.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(18.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::new(26.0, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(17.0, FontFamily::Monospace),
        );

        // 间距 / 控件高度
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.indent = 24.0;
        style.spacing.scroll.bar_width = 10.0;
    });

}

// =====================================================================
// 辅助：把某段状态存到 egui 临时数据里（不改 AppState）
// =====================================================================
fn with_temp<T, R>(
    ctx: &egui::Context,
    id: &str,
    default: impl FnOnce() -> T,
    f: impl FnOnce(&mut T) -> R,
) -> R
where
    T: Clone + Send + Sync + 'static,
{
    let id = egui::Id::new(id);
    let mut value: T = ctx
        .data_mut(|d| d.get_temp::<T>(id))
        .unwrap_or_else(default);
    let result = f(&mut value);
    ctx.data_mut(|d| d.insert_temp(id, value));
    result
}

// =====================================================================
// 1️⃣ 文本显示类
// =====================================================================
fn demo_text(ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("1️⃣ 文本显示类")
        .default_open(true)
        .show(ui, |ui| {
            ui.label("普通 label");
            ui.heading("heading 一级标题");
            ui.small("small 小字");
            ui.strong("strong 加粗");
            ui.weak("weak 弱化（灰）");
            ui.monospace("monospace 等宽字体");
            ui.code("fn main() {}");
            ui.colored_label(egui::Color32::RED, "红色 colored_label");
            ui.colored_label(
                egui::Color32::from_rgb(0, 128, 255),
                "蓝色 colored_label",
            );

            ui.separator();
            ui.label("—— RichText 富文本 ——");
            ui.label(
                egui::RichText::new("大号红色")
                    .size(24.0)
                    .color(egui::Color32::RED),
            );
            ui.label(egui::RichText::new("斜体").italics());
            ui.label(egui::RichText::new("加粗").strong());
            ui.label(egui::RichText::new("下划线").underline());
            ui.label(egui::RichText::new("删除线").strikethrough());
            ui.label(egui::RichText::new("等宽").monospace());
            ui.label(
                egui::RichText::new("背景高亮")
                    .background_color(egui::Color32::YELLOW)
                    .color(egui::Color32::BLACK),
            );

            ui.separator();
            ui.label("—— 链接 ——");
            ui.hyperlink("https://github.com/emilk/egui");
            ui.hyperlink_to("egui GitHub", "https://github.com/emilk/egui");
            ui.label(
                egui::RichText::new("带下划线的链接样式")
                    .underline()
                    .color(egui::Color32::LIGHT_BLUE),
            )
            .on_hover_text("悬停提示：这是一个链接");
        });
}

// =====================================================================
// 2️⃣ 文本输入类
// =====================================================================
fn demo_text_input(ui: &mut egui::Ui, ctx: &egui::Context) {
    egui::CollapsingHeader::new("2️⃣ 文本输入类").show(ui, |ui| {
        // 单行
        with_temp(ctx, "demo_single", String::new, |text| {
            ui.horizontal(|ui| {
                ui.label("单行输入：");
                ui.text_edit_singleline(text);
            });
        });

        // 多行
        with_temp(ctx, "demo_multi", String::new, |text| {
            ui.label("多行输入：");
            ui.add(
                egui::TextEdit::multiline(text)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
        });

        // 密码
        with_temp(ctx, "demo_pass", String::new, |text| {
            ui.horizontal(|ui| {
                ui.label("密码输入：");
                ui.add(egui::TextEdit::singleline(text).password(true));
            });
        });

        // 带提示
        with_temp(ctx, "demo_hint", String::new, |text| {
            ui.horizontal(|ui| {
                ui.label("带 hint：");
                ui.add(egui::TextEdit::singleline(text).hint_text("请输入..."));
            });
        });

        // 带字数统计
        with_temp(ctx, "demo_count", String::new, |text| {
            ui.horizontal(|ui| {
                ui.label("字数统计：");
                ui.text_edit_singleline(text);
                ui.label(format!("（{} 字）", text.chars().count()));
            });
        });

        // 可选中复制（只读）
        ui.horizontal(|ui| {
            ui.label("只读可复制：");
            ui.add(egui::Label::new("选中我就能复制").selectable(true));
        });
    });
}

// =====================================================================
// 3️⃣ 数值输入类
// =====================================================================
fn demo_number_input(ui: &mut egui::Ui, ctx: &egui::Context) {
    egui::CollapsingHeader::new("3️⃣ 数值输入类").show(ui, |ui| {
        // 浮点 Slider
        with_temp(ctx, "demo_slider_f", || 50.0_f32, |v| {
            ui.add(egui::Slider::new(v, 0.0..=100.0).text("滑块"));
        });

        // 整数 Slider
        with_temp(ctx, "demo_slider_i", || 10_i32, |v| {
            ui.add(egui::Slider::new(v, 0..=100).text("整数滑块"));
        });

        // 对数 Slider
        with_temp(ctx, "demo_slider_log", || 1.0_f32, |v| {
            ui.add(
                egui::Slider::new(v, 0.001..=100.0)
                    .logarithmic(true)
                    .text("对数滑块"),
            );
        });

        // DragValue 浮点
        with_temp(ctx, "demo_drag_f", || 1.0_f32, |v| {
            ui.horizontal(|ui| {
                ui.label("DragValue 浮点：");
                ui.add(egui::DragValue::new(v).speed(0.01).range(0.0..=10.0));
            });
        });

        // DragValue 整数
        with_temp(ctx, "demo_drag_i", || 5_i32, |v| {
            ui.horizontal(|ui| {
                ui.label("DragValue 整数：");
                ui.add(egui::DragValue::new(v).speed(1).range(0..=100));
            });
        });
    });
}

// =====================================================================
// 4️⃣ 按钮类
// =====================================================================
fn demo_buttons(ui: &mut egui::Ui, ctx: &egui::Context) {
    egui::CollapsingHeader::new("4️⃣ 按钮类").show(ui, |ui| {
        ui.horizontal(|ui| {
            if ui.button("普通按钮").clicked() {
                // 动作
            }
            ui.small_button("小按钮");
            ui.add_enabled(false, egui::Button::new("禁用按钮"));
            ui.add_enabled(true, egui::Button::new("可用按钮"));
        });

        ui.horizontal(|ui| {
            ui.button("带提示").on_hover_text("悬停时显示提示");
            ui.add(
                egui::Button::new("带填充色 ⚙")
                    .fill(egui::Color32::from_rgb(60, 60, 90)),
            );
        });

        ui.horizontal(|ui| {
            ui.link("链接按钮");
            ui.hyperlink_to("超链接", "https://example.com");
        });

        // 切换按钮
        with_temp::<bool, _>(ctx, "demo_toggle_btn", || false, |v| {
            ui.toggle_value(v, "切换按钮（toggle_value）");
        });

        // 整块禁用
        ui.add_enabled_ui(false, |ui| {
            let mut b = false;
            ui.button("整块禁用里的按钮");
            ui.checkbox(&mut b, "整块禁用里的复选框");
        });
    });
}

// =====================================================================
// 5️⃣ 选择类
// =====================================================================
fn demo_selection(ui: &mut egui::Ui, ctx: &egui::Context) {
    egui::CollapsingHeader::new("5️⃣ 选择类").show(ui, |ui| {
        // 单个 Checkbox
        with_temp(ctx, "demo_cb1", || false, |v| {
            ui.checkbox(v, "复选框（Checkbox）");
        });

        // 一组 Checkbox
        with_temp(ctx, "demo_cb_multi", || [false, false, false], |arr| {
            ui.label("一组复选框：");
            ui.checkbox(&mut arr[0], "选项 A");
            ui.checkbox(&mut arr[1], "选项 B");
            ui.checkbox(&mut arr[2], "选项 C");
        });

        // RadioButton
        with_temp(ctx, "demo_radio", || 0_usize, |v| {
            ui.label("单选（RadioButton）：");
            ui.radio_value(v, 0, "选项一");
            ui.radio_value(v, 1, "选项二");
            ui.radio_value(v, 2, "选项三");
        });

        // ComboBox
        with_temp(ctx, "demo_combo", || 0_usize, |v| {
            let options = ["苹果", "香蕉", "橙子", "葡萄"];
            egui::ComboBox::from_label("选择水果")
                .selected_text(options[*v])
                .show_ui(ui, |ui| {
                    for (i, opt) in options.iter().enumerate() {
                        ui.selectable_value(v, i, *opt);
                    }
                });
        });

        // SelectableLabel
        with_temp(ctx, "demo_sel_label", || 0_usize, |v| {
            ui.horizontal(|ui| {
                ui.label("可选中标签：");
                for i in 0..3 {
                    if ui.selectable_label(*v == i, format!("标签 {}", i)).clicked() {
                        *v = i;
                    }
                }
            });
        });

        // 颜色选择（RGB）
        with_temp(ctx, "demo_color_rgb", || [0.5_f32, 0.5, 0.5], |rgb| {
            ui.horizontal(|ui| {
                ui.label("RGB 颜色：");
                ui.color_edit_button_rgb(rgb);
            });
        });

        // 颜色选择（RGBA 非预乘）
        with_temp(ctx, "demo_color_rgba", || [0.5_f32, 0.5, 0.5, 0.5], |rgba| {
            ui.horizontal(|ui| {
                ui.label("RGBA 颜色：");
                ui.color_edit_button_rgba_unmultiplied(rgba);
            });
        });
    });
}

// =====================================================================
// 6️⃣ 进度与状态类
// =====================================================================
fn demo_progress(ui: &mut egui::Ui, ctx: &egui::Context) {
    egui::CollapsingHeader::new("6️⃣ 进度与状态类").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("固定进度条：");
            ui.add(egui::ProgressBar::new(0.6).text("60%"));
        });

        ui.horizontal(|ui| {
            ui.label("可控进度条：");
            with_temp(ctx, "demo_progress", || 0.3_f32, |v| {
                ui.add(egui::Slider::new(v, 0.0..=1.0));
                ui.add(egui::ProgressBar::new(*v).animate(true));
            });
        });

        ui.horizontal(|ui| {
            ui.label("加载中：");
            ui.spinner();
            ui.label("正在处理...");
        });
    });
}

// =====================================================================
// 📋 7️⃣ 表格类（新增）
// =====================================================================
#[derive(Clone, Debug)]
struct TableRow {
    name: String,
    age: i32,
    city: String,
    score: f32,
    active: bool,
}

const CITIES: [&str; 5] = ["北京", "上海", "广州", "深圳", "杭州"];

fn default_table_rows() -> Vec<TableRow> {
    vec![
        TableRow {
            name: "张三".into(),
            age: 25,
            city: "北京".into(),
            score: 88.5,
            active: true,
        },
        TableRow {
            name: "李四".into(),
            age: 30,
            city: "上海".into(),
            score: 92.0,
            active: true,
        },
        TableRow {
            name: "王五".into(),
            age: 28,
            city: "广州".into(),
            score: 75.5,
            active: false,
        },
        TableRow {
            name: "赵六".into(),
            age: 22,
            city: "深圳".into(),
            score: 81.0,
            active: true,
        },
        TableRow {
            name: "孙七".into(),
            age: 35,
            city: "杭州".into(),
            score: 67.0,
            active: false,
        },
    ]
}

fn demo_table(ui: &mut egui::Ui, ctx: &egui::Context) {
    egui::CollapsingHeader::new("📋 表格类（可编辑表格）")
        .default_open(true)
        .show(ui, |ui| {
            ui.label("用 `egui::Grid` 做的表格：带表头、斑马纹、可编辑、可增删行、可滚动。");

            with_temp(ctx, "demo_table_rows", default_table_rows, |rows: &mut Vec<TableRow>| {
                // —— 表格本体 ——
                egui::ScrollArea::vertical()
                    .id_salt("demo_table_scroll")
                    .max_height(300.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        egui::Grid::new("demo_table_grid")
                            .num_columns(6)
                            .striped(true)
                            .spacing([18.0, 8.0])
                            .min_col_width(90.0)
                            .show(ui, |ui| {
                                // 表头
                                ui.strong("姓名");
                                ui.strong("年龄");
                                ui.strong("城市");
                                ui.strong("分数");
                                ui.strong("在职");
                                ui.strong("操作");
                                ui.end_row();

                                let mut to_remove: Option<usize> = None;

                                for (i, row) in rows.iter_mut().enumerate() {
                                    // 姓名
                                    ui.add(
                                        egui::TextEdit::singleline(&mut row.name)
                                            .desired_width(110.0),
                                    );

                                    // 年龄
                                    ui.add(
                                        egui::DragValue::new(&mut row.age)
                                            .speed(1)
                                            .range(0..=150),
                                    );

                                    // 城市（下拉选择）
                                    egui::ComboBox::from_id_salt(("demo_city", i))
                                        .width(100.0)
                                        .selected_text(row.city.clone())
                                        .show_ui(ui, |ui| {
                                            for c in CITIES {
                                                ui.selectable_value(
                                                    &mut row.city,
                                                    c.to_string(),
                                                    c,
                                                );
                                            }
                                        });

                                    // 分数
                                    ui.add(
                                        egui::DragValue::new(&mut row.score)
                                            .speed(0.1)
                                            .range(0.0..=100.0)
                                            .fixed_decimals(1),
                                    );

                                    // 在职
                                    ui.checkbox(&mut row.active, "");

                                    // 删除
                                    if ui.small_button("🗑 删除").clicked() {
                                        to_remove = Some(i);
                                    }

                                    ui.end_row();
                                }

                                if let Some(i) = to_remove {
                                    rows.remove(i);
                                }
                            });
                    });

                // —— 操作按钮 ——
                ui.horizontal(|ui| {
                    if ui.button("➕ 添加一行").clicked() {
                        rows.push(TableRow {
                            name: "新用户".into(),
                            age: 18,
                            city: "北京".into(),
                            score: 60.0,
                            active: false,
                        });
                    }
                    if ui.button("🔄 恢复默认数据").clicked() {
                        *rows = default_table_rows();
                    }
                    if ui.button("🧹 清空").clicked() {
                        rows.clear();
                    }
                });

                // —— 统计信息 ——
                let total = rows.len();
                let active_count = rows.iter().filter(|r| r.active).count();
                let avg = if total > 0 {
                    rows.iter().map(|r| r.score).sum::<f32>() / total as f32
                } else {
                    0.0
                };

                ui.separator();
                ui.label(format!(
                    "共 {} 人 ｜ 在职 {} 人 ｜ 平均分 {:.1}",
                    total, active_count, avg
                ));

                if rows.is_empty() {
                    ui.weak("（表格为空，点「➕ 添加一行」试试）");
                }
            });
        });
}

// =====================================================================
// 8️⃣ 布局类
// =====================================================================
fn demo_layout(ui: &mut egui::Ui, _ctx: &egui::Context) {
    egui::CollapsingHeader::new("8️⃣ 布局类").show(ui, |ui| {
        ui.label("【horizontal 水平】");
        ui.horizontal(|ui| {
            ui.label("左");
            ui.label("中");
            ui.label("右");
        });

        ui.label("【vertical 垂直】");
        ui.vertical(|ui| {
            ui.label("上");
            ui.label("中");
            ui.label("下");
        });

        ui.label("【horizontal_wrapped 自动换行】");
        ui.horizontal_wrapped(|ui| {
            for i in 0..20 {
                ui.label(format!("项目 {}", i));
            }
        });

        ui.label("【columns 分栏】");
        ui.columns(2, |cols| {
            cols[0].label("第一栏");
            cols[0].label("内容 A");
            cols[1].label("第二栏");
            cols[1].label("内容 B");
        });

        ui.label("【Grid 表格（静态版）】");
        egui::Grid::new("demo_grid")
            .num_columns(3)
            .striped(true)
            .show(ui, |ui| {
                ui.label("姓名");
                ui.label("年龄");
                ui.label("城市");
                ui.end_row();

                ui.label("张三");
                ui.label("25");
                ui.label("北京");
                ui.end_row();

                ui.label("李四");
                ui.label("30");
                ui.label("上海");
                ui.end_row();
            });

        ui.label("【group 分组】");
        ui.group(|ui| {
            ui.label("组内内容 1");
            ui.label("组内内容 2");
        });

        ui.label("【scope 作用域（局部样式）】");
        ui.scope(|ui| {
            ui.style_mut().visuals.override_text_color = Some(egui::Color32::GREEN);
            ui.label("这段文字是绿色的");
        });

        ui.label("【固定尺寸 & 分配空间】");
        ui.horizontal(|ui| {
            ui.add_sized([80.0, 20.0], egui::Label::new("固定尺寸"));
            ui.allocate_space(egui::vec2(10.0, 0.0));
            ui.label("分配空间");
        });

        ui.label("【间距与分隔线】");
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(10.0);
        ui.label("上方有间距 + 分隔线");
    });
}

// =====================================================================
// 9️⃣ 折叠与容器类
// =====================================================================
fn demo_containers(ui: &mut egui::Ui, _ctx: &egui::Context) {
    egui::CollapsingHeader::new("9️⃣ 折叠与容器类").show(ui, |ui| {
        egui::CollapsingHeader::new("折叠面板（默认关闭）").show(ui, |ui| {
            ui.label("展开后的内容");
        });

        egui::CollapsingHeader::new("折叠面板（默认展开）")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("默认展开的内容");
            });

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("带边框的 Frame 内容");
        });

        egui::Frame::new()
            .fill(egui::Color32::from_rgb(30, 30, 50))
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.label("自定义背景色 Frame");
            });

        ui.label("滚动区域：");
        egui::ScrollArea::vertical()
            .id_salt("demo_scroll")
            .max_height(100.0)
            .show(ui, |ui| {
                for i in 0..30 {
                    ui.label(format!("滚动项 {}", i));
                }
            });
    });
}

// =====================================================================
// 🔟 菜单类
// =====================================================================
fn demo_menu(ui: &mut egui::Ui, _ctx: &egui::Context) {
    egui::CollapsingHeader::new("🔟 菜单类").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.menu_button("菜单按钮 ▼", |ui| {
                if ui.button("选项 1").clicked() {
                    ui.close();
                }
                if ui.button("选项 2").clicked() {
                    ui.close();
                }
                ui.separator();
                if ui.button("退出").clicked() {
                    ui.close();
                }
            });

            ui.menu_button("带子菜单 ▼", |ui| {
                ui.menu_button("更多", |ui| {
                    if ui.button("子选项 A").clicked() {
                        ui.close();
                    }
                    if ui.button("子选项 B").clicked() {
                        ui.close();
                    }
                });
            });
        });
    });
}

// =====================================================================
// 1️⃣1️⃣ 其它常用
// =====================================================================
fn demo_misc(ui: &mut egui::Ui, ctx: &egui::Context) {
    egui::CollapsingHeader::new("1️⃣1️⃣ 其它常用").show(ui, |ui| {
        // 悬停提示
        ui.label("把鼠标放上来查看提示").on_hover_text("这是 on_hover_text 提示文字");
        ui.button("悬停按钮").on_hover_text("按钮上的提示");

        ui.separator();

        // 点击后改变文字（配合临时状态）
        with_temp(ctx, "demo_click_text", || "还没点击".to_string(), |text| {
            if ui.button("点击我").clicked() {
                *text = format!("已点击！当前时间戳：{:?}", std::time::SystemTime::now());
            }
            ui.label(text.as_str());
        });

        ui.separator();

        // 浮动窗口（用 ctx 而不是 ui 创建）
        with_temp(ctx, "demo_window_open", || false, |open| {
            if ui.button("打开浮动窗口").clicked() {
                *open = true;
            }
            egui::Window::new("我的浮动窗口")
                .open(open)
                .resizable(true)
                .collapsible(true)
                .show(ctx, |ui| {
                    ui.label("这是窗口内容");
                    ui.separator();
                    ui.label("可以拖动、缩放、关闭");
                });
        });
    });
}