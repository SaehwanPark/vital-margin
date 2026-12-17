---
title: "CLI 모드 플레이 가이드"
lang: ko
---

# Vital Margin 플레이 가이드 (CLI 및 핵심 메커니즘)

**언어:** [English](../../guides/how-to-play.md) | **한국어**

[문서 홈](../index.md) | [설치 가이드](installation.md) | [GUI 가이드](gui-how-to-play.md) | [전략 및 메커니즘](strategy-and-mechanics.md) | [용어집](../reference/glossary.md)

---

## 🏥 경영 리더십 소개

**Vital Margin**에서 여러분은 가상의 미국 비영리 의료 시스템 최고경영자(CEO)가 됩니다. 목표는 재무 건전성과 지역사회 자선 사명을 지키면서 운영, 임상, 규제 및 경쟁상의 복합적 난관을 헤쳐 나가는 것입니다.

이 게임은 **결정론적**입니다. 동일한 난수 시드와 선택을 입력하면 항상 똑같은 결과가 나옵니다. 특히 **실제 엔진 상태**와 **행위자 관측**을 엄격히 분리하므로, 플레이어는 시장의 불확실성 속에서 경영 보고서와 공개 정보만 보고 판단해야 합니다.

---

## 🚀 빠른 실행: 터미널에서 플레이하기

1. **CLI 실행 (한국어 옵션)**:
   ```bash
   cargo run -- --lang ko
   ```
   (실행 중에도 어느 프롬프트에서나 `lang ko` 또는 `lang en`을 입력해 언어를 바꿀 수 있습니다. 환경 변수 `VITAL_MARGIN_LANG=ko`도 지원됩니다.)
2. **캠페인 선택**:
   - **`1`** (또는 Enter): **안정화 튜토리얼** (`stabilization-v1`)
   - **`2`** (또는 `c`): **경쟁 지역 시장** (`competitive-regional-v1`)
   - **`3`** (또는 `a`): **지역 제휴** (`regional-affiliation-v1`)
3. **시드 `42` 수락** 및 초보자 안내 모드(**`b`**)를 선택하면 친절한 객관식 안내와 함께 첫 게임을 진행할 수 있습니다.

> [!TIP]
> 지도, 카드, 슬라이더가 있는 시각적 인터페이스를 원하신다면 `cargo run --bin vital-margin-gui`를 실행해 `http://127.0.0.1:7878`로 접속하세요. 자세한 내용은 [GUI 가이드](gui-how-to-play.md)를 참고하세요.

---

## 🎮 캠페인 개요 및 구조

Vital Margin은 서로 다른 학습 목표를 가진 세 가지 독립 캠페인을 제공합니다:

| 캠페인 | 구조 | 핵심 메커니즘 | 권장 대상 |
| --- | --- | --- | --- |
| **안정화 튜토리얼** (`stabilization-v1`) | 5개의 추상화된 경영 턴 (달력 시간 없음) | 자본 지출, 인력 완화, 수가 요구, 접근성 공약에 대한 단계별 안내 프롬프트 | 모든 첫 플레이어 |
| **경쟁 지역 시장** (`competitive-regional-v1`) | 24개월 시뮬레이션 월간 턴 | 행동력(AP) 예산 관리, 동시 AI 경쟁자, 지연된 공개 신호, 다개월 자본 프로젝트 | 심층 전략 계획을 원하는 플레이어 |
| **지역 제휴** (`regional-affiliation-v1`) | 6개 순차 기관 의사결정 단계 | 파트너 평가, 태세(`pursue`/`defer`/`independent`), 공약, 규제 심사, 통합 모델 | 의료 M&A와 거버넌스에 관심 있는 플레이어 |

---

## 1. 안정화 튜토리얼 (`stabilization-v1`)

튜토리얼은 의료 시스템 경영의 핵심 상충관계를 소개하는 5턴 구조화 시나리오입니다:

```mermaid
graph LR
  T1["1턴: 초기 병상 및 수가"] --> T2["2턴: 주정부 접근성 의무"]
  T2 --> T3["3턴: 인력 압박"]
  T3 --> T4["4턴: 지역 연합"]
  T4 --> T5["5턴: 경쟁자 대응 및 분석"]
```

### 턴 진행 방식
CLI의 각 턴은 다음과 같이 진행됩니다:
1. **브리핑 및 관측 확인:** 현재 현금 여력, 병상 가동률, 인력 공석률, 시장 신호를 확인합니다.
2. **불확실성 범위 검토:** 가능한 확률적 변동 범위를 살펴봅니다.
3. **숫자 입력:** 안내된 항목(예: `staffed_beds`, `capital_spend`, `requested_rate`)의 정수를 공백으로 구분해 입력합니다.
4. **Enter로 기본값 수락:** 잘 모르겠다면 Enter를 눌러 권장 기본값을 사용할 수 있습니다.
5. **전이 결과 확인:** 노동조합, 민간 보험자, 지역사회 연합이 어떻게 반응하는지 확인합니다.
6. **종료 사후 분석:** 전체 리플레이 검증과 성과에 대한 인과 설명을 받습니다.

---

## 2. 경쟁 지역 시장 (`competitive-regional-v1`)

이 24개월 캠페인에서는 자율적인 AI 경쟁자(**서밋 케어**, **노스레이크 헬스**, **밸리 메모리얼**, **메트로 헬스**)를 상대로 경쟁합니다.

### 난이도 등급 및 행동력(AP) 예산
매달 경영자의 집중력과 실행 여력을 나타내는 **행동력(AP)** 예산이 주어집니다:

| 난이도 | 활성 AI 경쟁자 | 월간 AP 예산 | 전략 환경 |
| --- | --- | --- | --- |
| **쉬움 (Easy)** | 1곳 (서밋 케어) | **월 4 AP** | 충분한 경영 여력, 낮은 경쟁 압박 |
| **보통 (Normal)** | 2곳 (서밋 + 노스레이크) | **월 3 AP** | 균형 잡힌 지역 경쟁 |
| **어려움 (Hard)** | 3곳 (+ 밸리 메모리얼) | **월 3 AP** | 치열한 시장, 경쟁자들의 적극적인 점유율 경쟁 |
| **전문가 (Expert)** | 4곳 (+ 메트로 헬스) | **월 2 AP** | 제한된 경영 여력, 높은 경쟁 압박 |

---

## ⌨️ 경쟁 캠페인 명령어 레퍼런스

명령어는 간결한 `동사 인수=값` 문법을 사용합니다. 한 줄에 세미콜론(`;`)으로 구분하여 여러 명령을 함께 실행할 수 있습니다. (※ 명령어 동사와 인수 키는 영문 그대로 입력해야 합니다.)

```text
monitor target=northlake depth=1; recruit role=nurse headcount=4
```

### 전체 명령어 목록

| 동사 | 문법 | AP 비용 | 자원 소모 | 설명 |
| --- | --- | --- | --- | --- |
| **`hold`** | `hold` | **0 AP** | 없음 | 이번 달에 추가 행동을 하지 않고 자원을 보존합니다. |
| **`invest`** | `invest domain=<domain> amount=<1..40>` | **1 AP** | 금액만큼 현금 | 특정 임상 진료 영역에 자본을 투입해 역량을 확충합니다. |
| **`recruit`** | `recruit role=<role> headcount=<1..10>` | **1 AP** | 인원당 현금 $5 | 임상 또는 행정 인력을 채용합니다(직군별 배치 지연 있음). |
| **`monitor`** | `monitor target=<target> depth=<1..3>` | **depth와 동일** | 없음 | 경쟁 의료 시스템의 공개 및 운영 정보를 조사합니다. |
| **`negotiate`** | `negotiate payer=<payer> rate_posture=<posture>` | **1 AP** | 정치자본(PC) 2 | 민간 또는 공공 보험자와 수가 및 준수 태세를 협상합니다. |
| **`commit`** | `commit pledge_type=<type> level=<1..5>` | **1 AP** | 정치자본(PC) 1 | 지역사회 접근성, 임상 질, 인력 보호에 관한 대외 공약을 발표합니다. |
| **`project`** | `project kind=<kind> budget=<amount>` | **2–3 AP** | 월별 현금 분할 지출 | 대규모 다개월 자본 건설 프로젝트를 시작합니다(동시 최대 2건). |

### 유효한 매개변수 값

- **`domain` (`invest`용):**
  `beds`, `outpatient`, `technology`, `emergency`, `icu`, `obstetrics`, `psychiatric`, `cardiology`, `oncology`, `infusion`, `neurology`, `asc`
- **`role` (`recruit`용):**
  `nurse` (간호사, 1개월 지연), `physician` (전문의, 3개월 지연), `admin` (행정, 2개월 지연)
- **`target` (`monitor`용):**
  `northlake`, `summit`, `valley`, `metro`
- **`depth` (`monitor`용):**
  `1` (기본 공시), `2` (진료과 정보), `3` (심층 태세 및 보험자 목표)
- **`payer` (`negotiate`용):**
  `carrier_a`, `carrier_b`, `medicaid`, `medicare`
- **`rate_posture` (`negotiate`용):**
  `aggressive` (공격적 인상 요구), `neutral` (물가 반영 중립안), `conservative` (방어적 양보)
- **`pledge_type` (`commit`용):**
  `access` (자선 진료 및 클리닉 접근성), `quality` (임상 안전 기준), `workforce` (인력 비율 및 지원)
- **`kind` (`project`용):**
  `ehr_epic` (12개월, 2 AP), `ehr_cerner` (12개월, 2 AP), `tower` (12개월, 2 AP), `clinic_network` (9개월, 2 AP), `emergency_pavilion` (6개월, 2 AP), `icu_wing` (12개월, 3 AP), `obstetrics_unit` (9개월, 2 AP), `psychiatric_unit` (6개월, 2 AP), `cardiology_unit` (6개월, 2 AP), `oncology_unit` (9개월, 3 AP), `infusion_center` (6개월, 2 AP), `neurology_unit` (6개월, 2 AP), `asc_unit` (6개월, 2 AP)

---

## 3. 지역 제휴 (`regional-affiliation-v1`)

독립 지역 병원과의 합병 또는 전략적 제휴 평가를 6단계로 모델링한 캠페인입니다:

1. **1단계: 파트너 평가 (`assess`):** 파트너의 임상 질, 보험자 구성, 부채 부담 및 문화적 적합성을 점검합니다.
2. **2단계: 전략적 태세 (`posture`):** 공식 제휴 추진(`posture choice=pursue`), 보류(`defer`), 또는 독립 유지(`independent`)를 선택합니다.
3. **3단계: 공약 및 거버넌스 (`commit`):** 지역사회 자선 진료, 인력 보호, 진료 연속성 수준(`commit community=3 workforce=4 continuity=5`)을 정합니다.
4. **4단계: 규제 및 지역사회 심사 (`submit_review`):** 주정부 보건 당국과 공청회에 제휴안을 제출합니다.
5. **5단계: 심사 결과 및 통합 (`integrate`):** 조기 통합 시작(`integrate decision=begin`) 또는 거절(`decline`)을 선택합니다.
6. **6단계: 운영 사후 분석:** 재무 결과, 인력 사기, 지역사회 접근성 영향을 검토합니다.

---

## 💡 초보자 실전 예시

### 예시 시나리오: 경쟁 지역 시장 2개월차 (보통 난이도)

**경영진 보고서 요약:**
- 현금 여력: `주의(WATCH)`
- 간호사 공석률: 상승 중
- 정보 신호: 경쟁자 서밋 케어가 외래수술센터(ASC) 확장을 시사함
- 월간 예산: 3 AP 가용

**명령 배치 입력:**
```text
monitor target=summit depth=1; recruit role=nurse headcount=4
```

**이 계획이 효과적인 이유:**
1. `monitor target=summit depth=1` (1 AP): 서밋 케어의 프로젝트 일정을 파악해 다음 달에 맞불 외래수술센터(`asc_unit`)로 대응할지 결정할 수 있습니다.
2. `recruit role=nurse headcount=4` (1 AP): 인력 부족으로 이직률이 치솟기 전에 간호사 공석률을 안정화합니다.
3. 3 AP 중 2 AP만 사용하고 현금을 아껴 3개월차에 유연하게 대응할 여지를 남깁니다.

---

## ❓ 자주 묻는 질문 (FAQ)

### Q: 명령어 문법 오류를 입력했는데 턴이 그냥 넘어가나요?
**A:** 아닙니다! 검증 오류는 시뮬레이션을 진행시키지 않습니다. 호스트가 정확한 오류 원인을 알려주며 올바른 명령을 다시 입력할 수 있습니다.

### Q: 합리적인 결정을 내렸는데도 왜 영업수지가 하락했나요?
**A:** 지역 유행병, 거시 정책 변화, 경쟁자의 동시 행동이 확률적 마찰을 만듭니다. **사후 분석(Debrief)**에서 *결과 품질*과 별도로 *의사결정 품질*을 확인해 보세요.

### Q: 세션을 저장하거나 종료하려면 어떻게 하나요?
**A:** CLI에서 `q`, `quit`, 또는 `exit`를 입력하세요. 호스트가 자동으로 변경 불가능한 기록을 유지하고 체크포인트를 저장합니다.

---

## 📖 관련 가이드

- [GUI 모드 플레이 가이드](gui-how-to-play.md)
- [전략 및 메커니즘 가이드](strategy-and-mechanics.md)
- [핵심 용어집](../reference/glossary.md)
- [설치 및 첫 실행](installation.md)
