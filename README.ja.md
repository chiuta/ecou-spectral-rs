# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · **日本語** · [한국어](README.ko.md) · [中文](README.zh.md)

バージョン: 0.1.1 · 最終更新: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> ノイズ低減と音声検出のプラグインを備えた、Rust 製のネイティブなスペクトログラムエディターです。

Trade-free: トラッキングなし、広告なし、アカウント不要、オフラインで動作します。

新しいバージョンの確認は手動のみです。`cargo run -- check-update` は api.github.com に接続し、接続先にはあなたの IP アドレスが見えます。自動で実行されることはなく、ダウンロードもインストールも一切しません（`curl` が必要です）。

## ステータス

アルファ版: このリポジトリには、構造、データスキーマまたは最初のサンプル、そして貢献ガイドが含まれています。以下の範囲は計画であり、現在動作するものではありません。

## 予定している範囲

- WAV ローダー（hound）、ハン窓を使った STFT（rustfft、正弦波でテスト済み）、そしてオーバーラップ加算（overlap-add）による完全再構成を備えた逆 STFT。
- CLI からスペクトログラムを PNG に描画。
- プラグイン: スペクトル減算によるノイズ除去と、エネルギーに基づく音声区間検出器。プラグインの ABI（trait object または WASM）は `docs/plugins.md` で定めます。
- 時間–周波数領域のための CLI での選択（`--select t0-t1,f0-f1 --delete`）。
- symphonia による FLAC と MP3 の入力、およびクロスプラットフォームの CI（Windows、macOS、Linux）。

これらはまだどれも実装されていません。各項目は `ISSUES_GOOD_FIRST.md` に用意された課題です。

## 5 分で貢献する

1. このリポジトリをフォークします。
2. `data/plugins/example.json` を `data/plugins/` にコピーして編集します。
3. `python scripts/validate.py` を実行します。
4. プルリクエストを開きます。データへの貢献にコーディングは不要です。

## 最初に取り組みやすい課題

用意された課題は `ISSUES_GOOD_FIRST.md` をご覧ください。

## ライセンス

コード: Apache-2.0。提供されたデータ: 出典を明記してください。ファイルに別段の記載がない限り、同じライセンスで公開されます。

## サポート

このプロジェクトが役に立ったら、[コーヒーをおごって](https://buymeacoffee.com/echo.of.the.strings)いただけます。

## コントリビューター

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

プルリクエストに `@all-contributors please add @you for data` と書いて、ご自身を追加してください。

## 品質とセキュリティ

ローカルで実行した確認（2026-12-18）:

- cargo fmt --check、cargo clippy --workspace --all-targets -D warnings、cargo test --workspace: 問題なし。
- `cargo audit`: 未実行（検証環境にインストールされていません）。依存関係は Dependabot で追跡しています。
- Web ページ（`index.html`）: Lighthouse 12.8.2 のスコアを 2026-12-18 に、ローカルサーバー上で、圧縮なし、モバイルエミュレーション、速度を落とした 4G ネットワークという条件で測定しました。パフォーマンス 97、アクセシビリティ 100、ベストプラクティス 100、SEO 92。ダイアログ「品質とセキュリティ」は `index.html?calitate` または `#calitate` で開き、これらのスコアと、お使いのブラウザー上でその場で行う確認をあわせて表示します。
- 脆弱性の報告: [SECURITY.md](SECURITY.ja.md) をご覧ください（alexio@trom.tf）。
