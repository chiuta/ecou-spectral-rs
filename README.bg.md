# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Версия: 0.1.1 · Последна промяна: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативен редактор на спектрограми на Rust с приставки за намаляване на шума и откриване на глас.

Trade-free: без проследяване, без реклами, без акаунти, работи офлайн.

Проверката за нова версия е само ръчна: `cargo run -- check-update` се свързва с api.github.com, който вижда вашия IP адрес; тя никога не се стартира сама и не изтегля и не инсталира нищо (нужен е `curl`).

## Състояние

Алфа: хранилището съдържа структурата, схемата на данните или първите примери и ръководствата за принос. Обхватът по-долу е планът, а не онова, което работи днес.

## Планиран обхват

- Зареждане на WAV (hound), STFT с прозорец на Хан (rustfft), тествано върху синусоида, и обратно STFT с припокриване и събиране (overlap-add) и съвършено възстановяване.
- Изобразяване на спектрограма в PNG от командния ред.
- Приставки: намаляване на шума чрез спектрално изваждане и детектор на гласова активност, основан на енергията, с ABI на приставките (trait object или WASM), описан в `docs/plugins.md`.
- Избор от командния ред (`--select t0-t1,f0-f1 --delete`) за времево-честотни области.
- Вход FLAC и MP3 чрез symphonia и кръстосано-платформен CI (Windows, macOS, Linux).

Нищо от това още не е реализирано: всяка точка е готова задача в `ISSUES_GOOD_FIRST.md`.

## Допринесете за 5 минути

1. Направете форк на това хранилище.
2. Копирайте `data/plugins/example.json` в `data/plugins/` и го редактирайте.
3. Стартирайте `python scripts/validate.py`.
4. Отворете pull request — за принос с данни не е нужно програмиране.

## Лесни първи задачи

Готови задачи вижте в `ISSUES_GOOD_FIRST.md`.

## Лиценз

Код: Apache-2.0. Предоставени данни: посочете източника; те се публикуват при същия лиценз, освен ако файлът не казва друго.

## Подкрепа

Ако този проект ви е полезен, можете да [ми купите кафе](https://buymeacoffee.com/echo.of.the.strings).

## Участници

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Добавете себе си с `@all-contributors please add @you for data` в своя pull request.

## Качество и сигурност

Проверки, изпълнени локално (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings и cargo test --workspace: успешно.
- `cargo audit`: не е стартиран (не е инсталиран в средата за проверка); зависимостите се следят чрез Dependabot.
- Уеб страница (`index.html`): резултати от Lighthouse 12.8.2, измерени на 2026-12-18 на локален сървър, без компресия, с емулация на мобилно устройство и забавена мрежа 4G: производителност 97, достъпност 100, най-добри практики 100, SEO 92. Диалогът „Качество и сигурност“ се отваря с `index.html?calitate` или `#calitate` и показва тези резултати заедно с проверки, направени направо във вашия браузър.
- Докладване на уязвимости: вижте [SECURITY.md](SECURITY.bg.md) (alexio@trom.tf).
