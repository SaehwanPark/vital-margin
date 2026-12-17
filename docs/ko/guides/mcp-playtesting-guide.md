---
title: "MCP 및 AI 에이전트 플레이테스트 가이드"
lang: ko
---

# MCP 및 AI 에이전트 플레이테스트 가이드

**언어:** [English](../../guides/mcp-playtesting-guide.md) | **한국어**

[문서 홈](../index.md) | [설치 가이드](installation.md) | [GUI 가이드](gui-how-to-play.md) | [CLI 가이드](how-to-play.md) | [전략 가이드](strategy-and-mechanics.md) | [용어집](../reference/glossary.md)

---

이 가이드는 Model Context Protocol(MCP) 인터페이스, 루프백 GUI 호스트 및 제공된 Python 도구를 사용하여 Vital Margin의 자동화된 게임플레이 검증 증거를 실행하는 방법을 설명합니다.

## 현재 운영 원칙

기본적으로 `stabilization-v1`, `competitive-regional-v1`, `regional-affiliation-v1` 캠페인 전반에 걸쳐 에이전트 또는 스크립트 기반 정책을 사용합니다. MCP stdio 서버(`vital-margin-mcp`)는 프로세스 메모리 내에서 세션 상태, 검증, 행동 순서, 전이, 기록/리플레이 및 사후 분석을 소유합니다. 루프백 GUI 호스트(`vital-margin-gui`)는 구성된 경우 영구 체크포인트 아카이브, 검색 및 복원 기능을 추가로 제공하며, GUI와 MCP 클라이언트는 동일한 행위자 관측 투영(projection)을 소비합니다.

자동화된 증거는 기술적 검증을 제공하며, 인간 학습 효과, 실제 접근성, 법적 검토, 보정(calibration) 또는 정책 타당성을 입증하지는 않습니다.

---

## 아키텍처 개요

플레이테스트 하네스는 시뮬레이션 로직과 플레이어 클라이언트를 분리합니다:

1. **MCP/GUI 호스트:** Rust 실행 파일(`vital-margin-mcp`, `vital-margin-gui`)이 JSON-RPC/JSON DTO를 통해 제한된 stdio 및 루프백 HTTP 도구를 노출합니다. 두 인터페이스 모두 `GameSessionStore`와 호스트 소유 세션 상태를 사용합니다.
2. **Python 클라이언트 래퍼 (`scripts/play_game.py`):** MCP 서버를 하위 프로세스로 시작하고 초기화 핸드셰이크를 수행하며 다음 고수준 래퍼를 제공합니다:
   - 캠페인 세션 시작 (`start_session`)
   - 명령 제출 및 턴 진행 (`submit_turn`)
   - 세션 종료 및 사후 분석 수신 (`end_session`); 전체 기록이 필요한 경우 MCP `get_history` 도구를 직접 사용합니다.

---

## 자동화된 플레이테스트 실행

4가지 스크립트 프로필(재정 신중, 역량 성장, 균형 전략, 초보 첫 실행)을 안정화 및 경쟁 캠페인에서 실행하고 종료 지표 비교표를 출력하려면 다음을 실행하세요:

```bash
python3 scripts/run_automated_playtests.py
```

### 예상 출력
스크립트는 `vital-margin-mcp`를 빌드하고 로컬 stdio 바이너리를 실행하여 시드 `42`, `43`, `44`에 대해 각 프로필을 실행한 뒤 시드별 비교표와 요약 지표 범위를 출력합니다.

---

## 영문 상세 기록

v0.9~v0.13 단계별 실험 명령어, JSON 아티팩트 경로 및 감사 세부 내역은 [영문 MCP Playtesting Guide](../../guides/mcp-playtesting-guide.md) 및 [플레이테스트 프로토콜 (EN)](../../validation/playtesting.md)을 참고하세요.
