# Vital Margin

**언어:** [English](README.md) | **한국어**

Vital Margin은 재정, 인력, 정책, 지역사회 및 시장 압력이 서로 다른 방향으로 작용하는 환경에서 가상의 미국 비영리 의료 시스템(Health System)을 이끄는 결정론적 전략 게임입니다. 플레이어가 의사결정을 내리면, 호스트는 관측 가능한 정보, 변경된 내용, 그리고 여전히 불확실한 요소를 보고합니다.

현재 릴리스는 v0.15.0의 플레이 가능한 Rust 프로토타입입니다. 별도의 설치 프로그램이나 사전 빌드된 바이너리 없이 소스 코드 형태로 배포됩니다. 게임을 가장 쉽게 살펴볼 수 있는 방법은 GUI이며, CLI 역시 완전한 대안으로 제공됩니다. GUI(상단 **Language** 선택기)와 CLI(`--lang ko` 또는 실행 중 `lang ko` 입력) 모두 **한국어** 옵션을 지원합니다.

![Live competitive Brief workspace with executive metrics, the regional board, and public rival signals](docs/images/readme/gui-competitive-brief.png)

## 바로 플레이하기

가장 빠른 첫 실행 방법은 GUI 안정화 튜토리얼입니다. [초보자 설치 가이드](docs/ko/guides/installation.md)를 참고해 사전 요구 사항을 설치한 뒤 다음 명령을 실행하세요:

```bash
cargo run --bin vital-margin-gui
```

해당 터미널 창을 열어 둔 채 출력된 URL(일반적으로 `http://127.0.0.1:7878`)로 접속합니다. 상단 **Language** 선택기에서 **한국어**를 선택한 다음 **안정화 튜토리얼**(`stabilization-v1`)과 시드 `42`를 선택하세요. 브리핑(Brief) → 의사결정(Decide) → 처리 결과(Resolve) → 검토(Review) 작업 공간을 따라가며 진행할 수 있습니다. 튜토리얼은 5개의 추상화된 경영 의사결정으로 구성되어 있으며 달력 기간이나 난이도를 묻지 않습니다.

터미널을 선호한다면 `cargo run -- --lang ko`를 실행해 `stabilization-v1`을 위해 `1`을, 초보자 안내 선택지를 위해 `b`를 선택하고 시드 `42`를 수락하세요. [CLI 가이드](docs/ko/guides/how-to-play.md)에서 프롬프트와 경쟁 캠페인 명령어 어휘를 확인할 수 있습니다.

## 라이브 플레이 스크린샷

아래의 유지 관리 문서 캡처는 라이브 루프백 호스트에서 행위자에게 보이는 상태를 보여줍니다. 런타임이나 릴리스 에셋은 아닙니다.

| GUI 의사결정 작업 공간 | GUI 종료 검토 |
| --- | --- |
| ![Seed-42 stabilization tutorial decision workspace showing a host-provided action](docs/images/readme/gui-stabilization-decide.png)<br>*안정화 튜토리얼: 가시적 행동 하나를 선택합니다.* | ![Terminal regional-affiliation Review state with six stages, final status, commitments, and decision-quality explanation](docs/images/readme/gui-affiliation-debrief.png)<br>*지역 제휴: 6단계 종료 사후 분석 화면.* |

| CLI 초보자 선택 | CLI 경쟁 캠페인 보고서 |
| --- | --- |
| ![Beginner-guided stabilization choice without local usernames or filesystem paths](docs/images/readme/cli-stabilization-beginner.png)<br>*CLI 안정화: 안내형 첫 선택.* | ![Competitive executive report with the monthly command prompt](docs/images/readme/cli-competitive-report.png)<br>*CLI 경쟁 시장: 보고서 및 월간 명령 프롬프트.* |

캡처 세부 정보와 SHA-256 체크섬은 [스크린샷 매니페스트(EN)](docs/images/readme/README.md)에서 확인할 수 있습니다.

## 캠페인 선택

세 캠페인은 순차적 챕터가 아니라 서로 독립된 대안 모드입니다. 진행 상황, 의사결정 및 체크포인트는 캠페인 간에 이전되지 않습니다.

| 캠페인 | 목적 | 분량 | 인터페이스 동작 | 난이도 적용 | 권장 대상 |
| --- | --- | --- | --- | --- | --- |
| **안정화 튜토리얼** (`stabilization-v1`) | 접근성, 역량, 인력, 정책, 연합 및 경쟁자 압박에 관한 5개의 추상화된 경영 의사결정 | 5회 의사결정 (달력 기간 없음) | GUI는 단계별 호스트 제공 행동 카드를 표시하며, CLI에서는 초보자 안내 선택지를 제공합니다. | 난이도 설정 없음 | 모든 사용자의 첫 실행, 특히 신규 플레이어 |
| **경쟁 지역 시장** (`competitive-regional-v1`) | 월간 계획이 동시 AI 경쟁자 행동 및 지연된 공개 정보와 맞물리는 24개월 지역 시장 캠페인 | 24개월 | GUI는 월간 행동 레일과 브리핑/의사결정/처리 루프를 사용하며, CLI는 명령 배치를 입력받습니다. | 쉬움, 보통, 어려움, 전문가 등급에 따라 경쟁자 수와 월간 AP가 달라집니다. | 더 길고 정보가 제한된 전략 루프를 원하는 플레이어 |
| **지역 제휴** (`regional-affiliation-v1`) | 평가, 태세, 공약, 심사 및 조기 통합 또는 독립을 다루는 6단계 비영리 파트너 시나리오 | 6단계 | GUI와 CLI 모두 한 번에 하나의 단계별 의사결정을 제공합니다. | AI 경쟁자 및 난이도 없음 (법률·가치평가·반독점·거래 자문 아님) | 기관 적합성과 공약 균형 시나리오를 원하는 플레이어 |

경쟁 모드는 네트워크 멀티플레이어가 아닙니다. 경쟁자는 로컬 AI 또는 제한된 MCP 에이전트입니다. 모든 캠페인은 동일한 시드와 선택에 대해 결정론적으로 동작하며, 행위자에게 보이는 관측은 엔진의 실제 상태와 분리되어 있습니다. 지역 제휴 시나리오는 법률, 가치평가, 반독점 또는 거래 자문이 아닙니다.

## 1분 만에 설치하기

이 프로젝트는 소스 전용 체크아웃입니다. Rust/Cargo를 설치하고 GitHub ZIP(가장 간편한 방법)을 내려받거나 반복 업데이트를 위해 저장소를 클론한 뒤, 저장소 폴더에서 터미널을 열어 위의 GUI 명령을 실행하세요. macOS, Windows, Linux 전체 안내와 Cargo 확인, 업데이트, 체크포인트 주의사항 및 복구 FAQ는 [설치 및 첫 실행 가이드](docs/ko/guides/installation.md)에 있습니다.

## 자주 발생하는 첫 실행 문제 해결

- **`cargo` 또는 `git`을 찾을 수 없음:** [설치 가이드](docs/ko/guides/installation.md)의 공식 링크에서 도구를 설치한 뒤 터미널을 닫고 새 터미널을 열어 다시 시도하세요.
- **연결이 거부됨 (Connection refused):** GUI 호스트가 실행 중이 아니거나 컴파일이 아직 끝나지 않았습니다. Cargo 터미널을 열어 둔 상태에서 출력된 정확한 URL로 접속하세요.
- **페이지에 데모 데이터만 표시됨:** `gui/index.html`을 직접 열었을 때 발생합니다. 라이브 플레이를 위해 `cargo run --bin vital-margin-gui`를 실행하세요.
- **7878 포트가 이미 사용 중임:** 다른 GUI 호스트를 종료하거나 `cargo run --bin vital-margin-gui -- --bind 127.0.0.1:8787`로 실행하세요.
- **저장된 체크포인트가 보이지 않음:** 체크포인트는 호스트와 소스 체크아웃에 속합니다. 새로 시작하기 전에 GUI의 저장된 체크포인트 찾기 기능을 확인하세요.

더 많은 사례는 [문제 해결 FAQ](docs/ko/guides/installation.md#자주-묻는-질문-faq) 및 [GUI 복구 가이드](docs/ko/guides/gui-how-to-play.md)를 참고하세요.

## 현재 범위 및 한계

이 프로젝트는 완성된 교육 제품이나 실제 기관의 모델이 아닌 연구 및 교육용 프로토타입입니다. 게임 내 단위와 임계값은 실증적 예측치가 아니라 문서화된 추상화입니다. 자동화 및 AI 에이전트 플레이테스트는 기술적 증거만을 확립하며, 인간 학습, 실제 접근성, 교실 효과, 법적 결론 또는 정책 타당성을 입증하지 않습니다. 운영, 임상, 재무, 규제, 법률 또는 정책 결정에 이 게임을 사용하지 마세요.

라이브 호스트가 명령, 적법성, 전이, 기록, 리플레이, 체크포인트 및 사후 분석을 소유합니다. 공식 지원 브라우저 대상은 Chromium 최신 데스크톱입니다. Firefox, WebKit/Safari, 모바일 및 구형 브라우저 지원은 보류되었으며 검증되지 않았습니다.

## 더 알아보기

### 플레이어 문서 (한국어)

- [플레이어 문서 포털 (GitHub Pages - 한국어)](https://saehwanpark.github.io/vital-margin/ko/)
- [한국어 문서 색인](docs/ko/index.md)
- [설치 및 첫 실행](docs/ko/guides/installation.md)
- [GUI 모드 플레이 가이드](docs/ko/guides/gui-how-to-play.md)
- [CLI 모드 플레이 가이드](docs/ko/guides/how-to-play.md)
- [전략 및 메커니즘 가이드](docs/ko/guides/strategy-and-mechanics.md)
- [용어집](docs/ko/reference/glossary.md)

### 프로젝트 및 기여자 (영문)

- [기여자 문서 색인](docs/README.md)
- [프로젝트 명세](SPEC.md)
- [시스템 아키텍처](ARCHITECTURE.md)
- [제안서](docs/proposal.md)
- [로드맵](docs/roadmap.md)
- [설계 원칙](docs/design_principles.md)
- [변경 이력](CHANGELOG.md)

## 라이선스

[GPL-3](LICENSE)
