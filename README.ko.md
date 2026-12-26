# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · **한국어** · [中文](README.zh.md)

버전: 0.1.1 · 마지막 업데이트: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> 노이즈 감소와 음성 감지 플러그인을 갖춘, Rust로 만든 네이티브 스펙트로그램 편집기입니다.

Trade-free: 추적 없음, 광고 없음, 계정 없음, 오프라인에서 작동합니다.

새 버전 확인은 수동으로만 합니다. `cargo run -- check-update` 명령은 api.github.com에 접속하며, 상대방은 사용자의 IP 주소를 보게 됩니다. 자동으로 실행되지 않으며 아무것도 내려받거나 설치하지 않습니다(`curl` 필요).

## 상태

알파: 이 저장소에는 구조, 데이터 스키마 또는 첫 예제, 그리고 기여 가이드가 들어 있습니다. 아래 범위는 계획이며 오늘 작동하는 것이 아닙니다.

## 계획된 범위

- WAV 로더(hound), Hann 창을 사용하는 STFT(rustfft, 사인파로 테스트됨), 그리고 오버랩-애드(overlap-add)와 완전 복원을 지원하는 역 STFT.
- CLI에서 스펙트로그램을 PNG로 렌더링.
- 플러그인: 스펙트럼 차감 방식의 노이즈 제거와 에너지 기반 음성 활동 감지기. 플러그인 ABI(trait object 또는 WASM)는 `docs/plugins.md`에 정의되어 있습니다.
- 시간–주파수 영역을 위한 CLI 선택(`--select t0-t1,f0-f1 --delete`).
- symphonia를 통한 FLAC 및 MP3 입력, 그리고 크로스 플랫폼 CI(Windows, macOS, Linux).

이 중 아직 구현된 것은 없습니다. 각 항목은 `ISSUES_GOOD_FIRST.md`에 준비된 과제입니다.

## 5분 안에 기여하기

1. 이 저장소를 포크합니다.
2. `data/plugins/example.json`을 `data/plugins/`에 복사하고 편집합니다.
3. `python scripts/validate.py`를 실행합니다.
4. 풀 리퀘스트를 엽니다. 데이터 기여에는 코딩이 필요하지 않습니다.

## 처음 시작하기 좋은 과제

준비된 과제는 `ISSUES_GOOD_FIRST.md`를 참고하세요.

## 라이선스

코드: Apache-2.0. 기여된 데이터: 출처를 밝혀 주세요. 파일에 달리 명시되어 있지 않으면 같은 라이선스로 공개됩니다.

## 후원

이 프로젝트가 도움이 되셨다면 [커피 한 잔을 사 주셔도](https://buymeacoffee.com/echo.of.the.strings) 좋습니다.

## 기여자

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

풀 리퀘스트에 `@all-contributors please add @you for data`를 적어 자신을 추가하세요.

## 품질과 보안

로컬에서 실행한 점검(2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings, cargo test --workspace: 통과.
- `cargo audit`: 실행하지 않았습니다(점검 환경에 설치되어 있지 않음). 의존성은 Dependabot으로 추적합니다.
- 웹 페이지(`index.html`): Lighthouse 12.8.2 점수를 2026-12-18에 로컬 서버에서 압축 없이, 모바일 에뮬레이션과 속도를 낮춘 4G 네트워크 조건으로 측정했습니다. 성능 97, 접근성 100, 권장사항 100, SEO 92. “품질과 보안” 대화상자는 `index.html?calitate` 또는 `#calitate`로 열리며, 이 점수와 함께 사용 중인 브라우저에서 바로 수행한 점검을 보여 줍니다.
- 취약점 신고: [SECURITY.md](SECURITY.ko.md)를 참고하세요(alexio@trom.tf).
