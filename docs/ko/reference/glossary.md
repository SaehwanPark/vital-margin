---
title: "용어집"
lang: ko
---

# 용어집

**언어:** [English](../../reference/glossary.md) | **한국어**

[문서 홈](../index.md) | [설치 가이드](../guides/installation.md) | [GUI 가이드](../guides/gui-how-to-play.md) | [CLI 가이드](../guides/how-to-play.md) | [전략 가이드](../guides/strategy-and-mechanics.md)

**상태:** 유지 관리되는 용어 레퍼런스  
**대상:** 플레이어, 기여자, 도메인 리뷰어 및 플레이테스트 설계자  

이 용어집은 [`system-boundary.md`](../../design/system-boundary.md) 및 [`design_principles.md`](../../design_principles.md)에 맞춘 **Vital Margin**의 핵심 용어를 정의합니다.

---

## ⚙️ 시뮬레이션 코어

| 용어 | 정의 |
| --- | --- |
| **실제 상태 (True state)** | 결정론적 상태 전이 엔진 내부에 저장된 전체 모델링 세계 상태. |
| **관측 (Observation)** | 의사결정 시점에 특정 플레이어에게만 보이는 행위자별 보고 수치 및 지표. 숨겨진 경쟁자 선택과 미확정 미래 확률 입력은 제외됩니다. |
| **확정 입력 (Resolved inputs)** | 전이(transition) 실행 전에 시드 기반으로 계산된 확률적 값. |
| **전이 (Transition)** | 하나의 결정론적 단계: `이전 상태 + 플레이어 명령 + 확정 입력 + 규칙 세트 → 다음 상태`. |
| **기록 (History)** | 초기 상태(Genesis)와 추가 전용(append-only)으로 누적된 확정 전이 목록. |
| **상태 해시 (State hash)** | 리플레이 및 재현성 검증을 위해 정규화된 상태에서 계산되는 안정적인 64비트 FNV-1a 지문. |
| **리플레이 (Replay)** | 상태 해시와 실행 재현성을 수학적으로 검증하기 위해 초기 상태부터 확정된 전이를 처음부터 끝까지 다시 실행하는 과정. |
| **리플레이 아티팩트 (Replay artifact)** | 시드, 캠페인 규칙 세트 및 확정 기록이 포함된 버전 관리 텍스트 내보내기 파일. |

---

## 🏛️ 경영 자원 및 경제

| 용어 | 정의 |
| --- | --- |
| **행동력 (Action Points, AP)** | 한 달에 경영자가 제출할 수 있는 전략 명령 수를 제한하는 월간 경영 집중력 예산(예: 보통 난이도 기준 월 3 AP). |
| **현금 여력 (Cash Runway)** | 보유 현금이 고갈되기까지 남은 추정 개월 수(`여유(comfortable)`, `주의(watch)`, `긴축(strained)`, `위험(critical)`). |
| **정치자본 (Political Capital, PC)** | 수가 협상을 진행하거나 구속력 있는 대외 공약을 발표할 때 소모되는 대외 영향력 및 옹호 자원. |
| **영업수지 / 영업이익률 (Operating Margin)** | 순영업수익에서 운영비를 뺀 값(또는 비율)으로, 일상적인 의료 서비스 제공의 수익성을 나타냅니다. |
| **인력 신뢰 (Workforce Trust)** | 직원 사기 및 유지 지수(0%~100%). 신뢰가 높으면 임상 인력 유지율이 높아지고, 낮으면 간호사 공석률과 이직률이 가속화됩니다. |
| **자본 프로젝트 (Capital Project)** | 매월 현금이 분할 지출되는 다개월 인프라·IT 사업(예: `asc_unit`, `tower`, `ehr_epic`, 동시 진행 최대 2건). |

---

## 🎮 행위자 및 명령어

| 용어 | 정의 |
| --- | --- |
| **플레이어 명령 (Player command)** | 시뮬레이션 호스트에 제출되는 검증된 경영 행동(예: `invest`, `recruit`, `monitor`, `negotiate`, `commit`, `project`, `hold`). |
| **동시 처리 (Simultaneous resolution)** | 플레이어 명령과 모든 자율 AI 경쟁자 계획이 동일한 월간 단계에서 동시에 처리되는 실행 방식. |
| **AI 플레이어 (AI player)** | 동일한 명령 카탈로그를 사용하여 지역 시장 점유율을 놓고 경쟁하는 게임 내 자율 의료 시스템(예: 서밋 케어, 노스레이크 헬스). |
| **AI 에이전트 플레이테스터** | 자동화된 검증 증거를 생성하기 위해 MCP 또는 루프백 GUI를 통해 실행되는 외부 테스트 클라이언트(게임 내 AI 경쟁자와는 구별됨). |
| **NPC 행위자** | 시장 상황에 반응하는 외부 기관(민간 보험자, Medicaid/Medicare 규제 당국, 노동조합, 지역사회 연합). |
| **귀인 효과 (Attributed effect)** | 턴 처리 후 원장에서 특정 지표 변화를 행동이나 외부 사건에 명시적으로 연결해 표시한 변화량. |
| **행위자 카드 (Actor card)** | 기관 행위자의 권한, 유인 구조 및 의사결정 절차를 정의한 명세. |

---

## 🎓 교육 및 사후 분석 개념

| 용어 | 정의 |
| --- | --- |
| **사후 분석 (Debrief)** | 확정된 기록과 가시적 관측치를 바탕으로 생성되는 실행 종료 인과 설명. |
| **의사결정 품질 (Decision quality)** | *의사결정 당시에 보였던 정보만을 기준으로* 경영자의 선택이 합리적이고 시의적절하며 정당화될 수 있었는지 회고적으로 평가한 지표. |
| **결과 품질 (Outcome quality)** | 예측 불가능한 경쟁자 행동과 확률적 충격을 모두 반영한 후 실현된 최종 상태 지표. |
| **공약 이행 격차 (Pledge Follow-Through Gap)** | 운영 역량과 자본 투자로 뒷받침하지 않은 채 높은 대외 접근성·인력 공약을 반복할 때 발생하는 괴리. |

---

## 📦 캠페인 및 시나리오

| 용어 | 정의 |
| --- | --- |
| **캠페인 (Campaign)** | 독립적으로 플레이 가능한 게임 모드: `stabilization-v1` (5턴 튜토리얼), `competitive-regional-v1` (24개월 경쟁), `regional-affiliation-v1` (6단계 제휴 시나리오). |
| **시나리오 (Scenario)** | 초기 세계 상태, 행위자 구성 및 학습 목표가 패키징된 구성 파일. |
| **수직 슬라이스 (Vertical slice)** | 게임 설계, 시뮬레이션 결정론 및 사용자 경험을 입증하는 범위가 한정된 종단 간 플레이 가능 구간. |
| **추상화 (Abstraction)** | 실증적 예측 보정을 주장하지 않고 보건의료 정책 메커니즘을 설명하기 위해 의도적으로 단순화한 설계. |

---

## 🔗 관련 문서 (영문)

- [`system-boundary.md`](../../design/system-boundary.md)
- [`actor-cards.md`](../../design/actor-cards.md)
- [`competitive-scenario-brief.md`](../../design/competitive-scenario-brief.md)
- [`gameplay-competitive-sketch.md`](../../design/gameplay-competitive-sketch.md)
- [`versioning-policy.md`](../../reference/versioning-policy.md)
