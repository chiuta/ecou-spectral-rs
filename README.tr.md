# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Sürüm: 0.1.0 · Son güncelleme: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Gürültü azaltma ve ses algılama eklentileri olan, yerel Rust ile yazılmış bir spektrogram düzenleyici.

Trade-free: izleme yok, reklam yok, hesap yok, çevrimdışı çalışır.

## Durum

Alfa: depo yapıyı, veri şemasını veya ilk örnekleri ve katkı kılavuzlarını içerir. Aşağıdaki kapsam bir plandır, bugün çalışan şey değildir.

## Planlanan kapsam

- Bir WAV yükleyici (hound), bir sinüs dalgasıyla sınanmış Hann pencereli bir STFT (rustfft) ve çakışma-toplama yöntemiyle mükemmel yeniden oluşturma sağlayan bir ters STFT.
- CLI üzerinden spektrogramların PNG olarak çizilmesi.
- Eklentiler: spektral çıkarma ile gürültü azaltma ve enerji tabanlı bir ses etkinliği algılayıcı; eklenti ABI'si (trait object veya WASM) `docs/plugins.md` içinde belirtilmiştir.
- Zaman–frekans bölgeleri için bir CLI seçimi (`--select t0-t1,f0-f1 --delete`).
- symphonia aracılığıyla FLAC ve MP3 girişi ve çok platformlu CI (Windows, macOS, Linux).

Bunların hiçbiri henüz uygulanmadı: her madde `ISSUES_GOOD_FIRST.md` içinde hazır bir görevdir.

## 5 dakikada katkıda bulunun

1. Bu depoyu fork edin.
2. `data/plugins/example.json` dosyasını `data/plugins/` içine kopyalayın ve düzenleyin.
3. `python scripts/validate.py` komutunu çalıştırın.
4. Bir pull request açın — veri katkıları kodlama gerektirmez.

## İyi ilk görevler

Hazır görevler için `ISSUES_GOOD_FIRST.md` dosyasına bakın.

## Lisans

Kod: MIT. Katkı olarak verilen veriler: kaynağını belirtin; dosya aksini söylemedikçe aynı lisansla yayımlanır.

## Destek

Bu proje işinize yarıyorsa [bana bir kahve ısmarlayabilirsiniz](https://buymeacoffee.com/echo.of.the.strings).

## Katkıda bulunanlar

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Pull request'inizde `@all-contributors please add @you for data` yazarak kendinizi ekleyin.
