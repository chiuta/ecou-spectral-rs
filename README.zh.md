# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **中文**

版本：0.1.1 · 最后更新：2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> 一款用 Rust 编写的原生频谱图编辑器，带有降噪和语音检测插件。

Trade-free：无跟踪、无广告、无需账号，可离线使用。

仅支持手动检查新版本：`cargo run -- check-update` 会连接 api.github.com，对方能看到你的 IP 地址；它绝不会自行运行，也不下载或安装任何内容（需要 `curl`）。

## 状态

Alpha：仓库包含结构、数据模式或最初的示例，以及贡献指南。以下范围是计划，而不是目前已经可用的功能。

## 计划范围

- WAV 加载器（hound）、使用汉宁窗的 STFT（rustfft，已用正弦波测试），以及具备重叠相加（overlap-add）和完美重构的逆 STFT。
- 通过命令行将频谱图渲染为 PNG。
- 插件：基于谱减法的降噪，以及基于能量的语音活动检测器；插件 ABI（trait object 或 WASM）在 `docs/plugins.md` 中定义。
- 针对时间–频率区域的命令行选择（`--select t0-t1,f0-f1 --delete`）。
- 通过 symphonia 输入 FLAC 和 MP3，以及跨平台 CI（Windows、macOS、Linux）。

以上内容尚未实现：每一项都是 `ISSUES_GOOD_FIRST.md` 中现成的任务。

## 5 分钟参与贡献

1. 复刻（fork）此仓库。
2. 将 `data/plugins/example.json` 复制到 `data/plugins/` 并编辑。
3. 运行 `python scripts/validate.py`。
4. 提交拉取请求——贡献数据无需编写代码。

## 适合新手的任务

现成的任务请见 `ISSUES_GOOD_FIRST.md`。

## 许可证

代码：Apache-2.0。贡献的数据：请注明来源；除非文件另有说明，否则以相同许可证发布。

## 支持

如果这个项目对你有用，可以[请我喝杯咖啡](https://buymeacoffee.com/echo.of.the.strings)。

## 贡献者

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

在拉取请求中使用 `@all-contributors please add @you for data` 添加你自己。

## 质量与安全

在本地运行的检查（2026-12-18）：

- cargo fmt --check、cargo clippy --workspace --all-targets -D warnings 和 cargo test --workspace：通过。
- `cargo audit`：未运行（验证环境中未安装）；依赖项由 Dependabot 跟踪。
- 网页（`index.html`）：Lighthouse 12.8.2 的得分于 2026-12-18 在本地服务器上测得，未启用压缩，采用移动端模拟和限速的 4G 网络：性能 97、无障碍 100、最佳实践 100、SEO 92。“质量与安全”对话框可通过 `index.html?calitate` 或 `#calitate` 打开，它会显示这些得分，以及直接在你的浏览器中完成的检查。
- 漏洞报告：请参阅 [SECURITY.md](SECURITY.zh.md)（alexio@trom.tf）。
