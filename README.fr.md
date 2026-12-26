# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Version : 0.1.1 · Dernière mise à jour : 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Éditeur de spectrogrammes natif en Rust, avec plugins de réduction de bruit et de détection vocale.

Trade-free : sans suivi, sans publicité, sans compte, fonctionne hors ligne.

La recherche d’une nouvelle version est uniquement manuelle : `cargo run -- check-update` contacte api.github.com, qui voit votre adresse IP ; elle ne se lance jamais toute seule, ne télécharge et n’installe rien (nécessite `curl`).

## État

Alpha : le dépôt contient la structure, le schéma de données ou les premiers exemples et les guides de contribution. Le périmètre ci-dessous est le plan, pas ce qui fonctionne aujourd’hui.

## Périmètre prévu

- Un chargeur WAV (hound), une STFT à fenêtre de Hann (rustfft) testée sur une sinusoïde, et une STFT inverse avec overlap-add et reconstruction parfaite.
- Rendu du spectrogramme en PNG depuis la ligne de commande.
- Des plugins : réduction de bruit par soustraction spectrale et détecteur d’activité vocale fondé sur l’énergie, avec l’ABI des plugins (objet-trait ou WASM) spécifiée dans `docs/plugins.md`.
- Une sélection en ligne de commande (`--select t0-t1,f0-f1 --delete`) pour des régions temps–fréquence.
- Entrée FLAC et MP3 via symphonia, et CI multiplateforme (Windows, macOS, Linux).

Rien de tout cela n’est encore implémenté : chaque point est une tâche prête dans `ISSUES_GOOD_FIRST.md`.

## Contribuer en 5 minutes

1. Forkez ce dépôt.
2. Copiez `data/plugins/example.json` dans `data/plugins/` et modifiez-le.
3. Lancez `python scripts/validate.py`.
4. Ouvrez une pull request — aucune programmation n'est nécessaire pour les données.

## Bonnes premières tâches

Voir `ISSUES_GOOD_FIRST.md` pour des tâches toutes prêtes.

<!-- fff:quality:start -->
## Qualité et sécurité

**Lighthouse** (2026-12-18 ; v12.8.2 ; émulation mobile, serveur local sans compression) : performance 97 · accessibilité 100 · bonnes pratiques 100 · SEO 92.

Les scores ont été mesurés sur un serveur local sans compression ; sur d'autres hébergements, les résultats peuvent différer.

**Page qualité en direct :** ajoutez `?calitate` à l'adresse de la page (ou `#calitate` après celle-ci) pour voir les cercles de score, les contrôles de performance mesurés dans votre propre navigateur et les contrôles de sécurité (HTTPS, Content-Security-Policy, cookies, hôtes tiers et plus encore).

- **Content-Security-Policy :** la page déclare une politique stricte pour les scripts, qui n'autorise ni `unsafe-inline` ni `unsafe-eval`.
- **Aucune connexion externe déclarée :** la page ne déclare aucun hôte sortant (egress: none).
- **Signalement des vulnérabilités :** voir `SECURITY.md`.
- **Mises à jour des dépendances :** Dependabot est activé (`.github/dependabot.yml`).

Le détail des derniers contrôles (formatage, linting, tests, audit des dépendances) figure dans le README principal.
<!-- fff:quality:end -->

## Licence

Code : Apache-2.0. Données contribuées : indiquez la source ; elles sont publiées sous la même licence sauf mention contraire.

## Soutien

Si ce projet vous est utile, vous pouvez [m'offrir un café](https://buymeacoffee.com/echo.of.the.strings).
