# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Sürüm: 0.1.1 · Son güncelleme: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Gürültü azaltma ve ses algılama eklentileri olan, Rust ile yazılmış yerel bir spektrogram düzenleyicisi.

Trade-free: izleme yok, reklam yok, hesap yok, çevrimdışı çalışır.

Yeni sürüm denetimi yalnızca elle yapılır: `cargo run -- check-update`, IP adresinizi gören api.github.com ile bağlantı kurar; kendiliğinden hiç çalışmaz, hiçbir şey indirmez veya kurmaz (`curl` gerekir).

## Durum

Alfa: depo yapıyı, veri şemasını veya ilk örnekleri ve katkı kılavuzlarını içerir. Aşağıdaki kapsam bir plandır, bugün çalışan şey değil.

## Planlanan kapsam

- Bir WAV yükleyici (hound), Hann pencereli bir STFT (rustfft; sinüs dalgası üzerinde test edilmiştir) ve örtüşme-toplama (overlap-add) ile kusursuz yeniden oluşturma sağlayan ters STFT.
- Komut satırından spektrogramın PNG olarak çizilmesi.
- Eklentiler: spektral çıkarma ile gürültü giderme ve enerji tabanlı bir ses etkinliği dedektörü; eklenti ABI'si (trait object veya WASM) `docs/plugins.md` içinde belirtilmiştir.
- Zaman–frekans bölgeleri için bir komut satırı seçimi (`--select t0-t1,f0-f1 --delete`).
- symphonia ile FLAC ve MP3 girişi ve platformlar arası CI (Windows, macOS, Linux).

Bunların hiçbiri henüz uygulanmadı: her madde `ISSUES_GOOD_FIRST.md` içinde hazır bir görevdir.

## 5 dakikada katkıda bulunun

1. Bu depoyu çatallayın (fork).
2. `data/plugins/example.json` dosyasını `data/plugins/` içine kopyalayın ve düzenleyin.
3. `python scripts/validate.py` komutunu çalıştırın.
4. Bir çekme isteği (pull request) açın — veri katkıları için kod yazmak gerekmez.

## İlk katkı için uygun görevler

Hazır görevler için `ISSUES_GOOD_FIRST.md` dosyasına bakın.

## Lisans

Kod: Apache-2.0. Katkı olarak verilen veriler: kaynağını belirtin; dosya aksini söylemedikçe aynı lisansla yayımlanır.

## Destek

Bu proje işinize yarıyorsa [bana bir kahve ısmarlayabilirsiniz](https://buymeacoffee.com/echo.of.the.strings).

## Katkıda bulunanlar

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Çekme isteğinizde `@all-contributors please add @you for data` yazarak kendinizi ekleyin.

## Kalite ve güvenlik

Yerelde çalıştırılan kontroller (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings ve cargo test --workspace: başarılı.
- `cargo audit`: çalıştırılmadı (doğrulama ortamında kurulu değil); bağımlılıklar Dependabot ile izleniyor.
- Web sayfası (`index.html`): Lighthouse 12.8.2 puanları, 2026-12-18 tarihinde yerel bir sunucuda, sıkıştırmasız, mobil emülasyonla ve yavaşlatılmış 4G ağıyla ölçüldü: performans 97, erişilebilirlik 100, en iyi uygulamalar 100, SEO 92. “Kalite ve güvenlik” iletişim kutusu `index.html?calitate` veya `#calitate` ile açılır ve bu puanları, doğrudan kendi tarayıcınızda yapılan kontrollerle birlikte gösterir.
- Güvenlik açıklarını bildirme: [SECURITY.md](SECURITY.tr.md) dosyasına bakın (alexio@trom.tf).
