# eframe 模板

[![依赖状态](https://deps.rs/repo/github/emilk/eframe_template/status.svg)](https://deps.rs/repo/github/emilk/eframe_template)
[![构建状态](https://github.com/emilk/eframe_template/workflows/CI/badge.svg)](https://github.com/emilk/eframe_template/actions?workflow=CI)

这是一个用于 [eframe](https://github.com/emilk/egui/tree/master/crates/eframe) 的模板仓库，eframe 是一个使用 [egui](https://github.com/emilk/egui/) 编写应用的框架。

其目标是成为开始用 Rust 编写 GUI 应用的最简单方式。

你可以将应用编译为原生应用或 Web 应用，并使用 GitHub Pages 进行分享。

## 入门

首先在 https://github.com/emilk/eframe_template/ 点击“Use this template”，或者按照[这些说明](https://docs.github.com/en/free-pro-team@latest/github/creating-cloning-and-archiving-repositories/creating-a-repository-from-a-template)操作。

更改 crate 的名称：为你的项目选择一个好名字，并在以下位置将其改为该名称：
* `Cargo.toml`
    * 将 `package.name` 从 `eframe_template` 改为 `your_crate`。
    * 更改 `package.authors`
* `main.rs`
    * 将 `eframe_template::TemplateApp` 改为 `your_crate::TemplateApp`
* `index.html`
    * 将 `<title>eframe template</title>` 改为 `<title>your_crate</title>`。可选。
* `assets/sw.js`
  * 将 `'./eframe_template.js'` 改为 `./your_crate.js`（在 `filesToCache` 数组中）
  * 将 `'./eframe_template_bg.wasm'` 改为 `./your_crate_bg.wasm`（在 `filesToCache` 数组中）

或者，你可以运行 `fill_template.sh`，它会询问所需的名称和电子邮件，并为你执行上述修改。如果你在 GitHub 之外克隆此仓库，因而无法使用其模板功能，这会特别有用。

### 学习 egui

`src/app.rs` 包含一个简单的示例应用。这只是为了提供一些灵感——如果你愿意，其中大部分内容都可以删除。

官方 egui 文档位于 <https://docs.rs/egui>。如果你更喜欢观看视频介绍，请查看 <https://www.youtube.com/watch?v=NtUkr_z7l84>。如需灵感，请查看 [egui Web 演示](https://emilk.github.io/egui/index.html)，并跟随其中的链接查看其源代码。

### 本地测试

`cargo run --release`

在 Linux 上，你需要先运行：

`sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev`

在 Fedora Rawhide 上，你需要运行：

`dnf install clang clang-devel clang-tools-extra libxkbcommon-devel pkg-config openssl-devel libxcb-devel gtk3-devel atk fontconfig-devel`

### 本地 Web

你可以将应用编译为 [WASM](https://en.wikipedia.org/wiki/WebAssembly)，并将其发布为网页。

我们使用 [Trunk](https://trunk-rs.github.io/trunk) 来构建 Web 目标。
1. 使用 `rustup target add wasm32-unknown-unknown` 安装所需目标。
2. 使用 `cargo install --locked trunk` 安装 Trunk。
3. 运行 `trunk serve`，在 `http://127.0.0.1:8080` 上构建并提供服务。如果你编辑项目，Trunk 会自动重新构建。
4. 在浏览器中打开 `http://127.0.0.1:8080/index.html#dev`。请参阅下面的警告。

> `assets/sw.js` 脚本会尝试缓存我们的应用，并在无法连接到服务器时加载缓存版本，使你的应用可以离线工作（类似 PWA）。
> 在 `index.html` 后附加 `#dev` 将跳过此缓存，允许我们在开发期间加载最新构建。

### Web 部署
1. 只需运行 `trunk build --release`。
2. 它会生成一个 `dist` 目录，作为一个“静态 HTML”网站。
3. 将 `dist` 目录上传到众多免费托管网站中的任意一个，包括 [GitHub Pages](https://docs.github.com/en/free-pro-team@latest/github/working-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)。
4. 如果你启用它，我们已经提供了一个工作流，可以自动将我们的应用部署到 GitHub Pages。
> 要启用 GitHub Pages，你需要转到 Repository -> Settings -> Pages -> Source -> 设置为 `gh-pages` 分支和 `/`（根目录）。
>
> 如果 `Source` 中没有 `gh-pages`，只需创建并推送一个名为 `gh-pages` 的分支，它就应该会出现。
>
> 如果你将 `main` 分支重命名为其他名称（比如你以 `master` 作为初始分支重新初始化了仓库），请务必编辑 GitHub 工作流 `.github/workflows/pages.yml` 文件以反映该更改
> ```yml
> on:
>   push:
>     branches:
>       - <branch name>
> ```

你可以在 <https://emilk.github.io/eframe_template/> 测试模板应用。

## 更新 egui

截至 2023 年，egui 仍在积极开发中，频繁发布带有破坏性变更的版本。[eframe_template](https://github.com/emilk/eframe_template/) 将同步更新，以始终使用最新版本的 egui。

更新 `egui` 和 `eframe` 时，建议一次只更新一个版本，并阅读 [egui 变更日志](https://github.com/emilk/egui/blob/master/CHANGELOG.md) 和 [eframe 变更日志](https://github.com/emilk/egui/blob/master/crates/eframe/CHANGELOG.md) 中的变更。