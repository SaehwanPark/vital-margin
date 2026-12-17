---
title: "설치 및 첫 실행"
lang: ko
---

# 설치 및 첫 실행

**언어:** [English](../../guides/installation.md) | **한국어**

[문서 홈](../index.md) | [GUI 가이드](gui-how-to-play.md) | [CLI 가이드](how-to-play.md) | [전략 가이드](strategy-and-mechanics.md) | [용어집](../reference/glossary.md)

---

이 가이드는 개발자 도구를 한 번도 사용해 본 적이 없는 첫 플레이어를 위한 안내입니다. 별도의 계정, 데이터베이스 또는 웹 서버가 필요하지 않습니다. 현재 이 프로젝트는 소스 코드 형태로 배포되므로, 첫 컴파일 시 Rust 의존성을 내려받는 데 몇 분 정도 걸릴 수 있습니다.

이 프로젝트는 **macOS**, **Windows**, **Linux** 환경에서의 소스 빌드를 지원합니다. 검증된 브라우저 대상은 **Chromium 최신 데스크톱**(Chrome, Edge, Brave, Chromium)이며, 다른 브라우저는 지원이 보류되어 있습니다.

---

## 1. 사전 요구 사항 설치

### Rust 및 Cargo
Rust는 이 게임이 작성된 프로그래밍 언어이며, Cargo는 게임을 컴파일하고 실행하는 명령줄 도구입니다. 공식 [Rust 설치 가이드](https://www.rust-lang.org/learn/get-started)를 따라 설치하세요:

- **macOS 또는 Linux:** 터미널(Terminal) 창을 열고 `rustup`으로 설치합니다:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Windows:** [rustup.rs](https://rustup.rs)에서 `rustup-init.exe` 설치 프로그램을 내려받아 실행합니다. 아래 안내의 Windows 명령은 기본 명령줄 창인 **PowerShell** 기준입니다.

설치가 끝나면 **터미널이나 PowerShell 창을 닫고 새 창을 여세요.** 그래야 시스템의 PATH 환경 변수가 갱신됩니다.

새 창에서 두 명령이 정상 작동하는지 확인합니다:
```bash
rustc --version
cargo --version
```
각 명령이 버전 번호(예: `cargo 1.80.0 ...`)를 출력해야 합니다. "command not found" 또는 인식할 수 없는 명령이라는 오류가 나오면 아래 [FAQ](#자주-묻는-질문-faq)를 참고하세요.

### 선택 사항: Git
Git은 `git pull`로 빠르고 반복적으로 업데이트할 때 유용합니다. ZIP 압축 파일로 내려받는 경우에는 필수가 아닙니다. [git-scm.com/downloads](https://git-scm.com/downloads)에서 설치한 뒤 확인하세요:
```bash
git --version
```

---

## 2. 게임 소스 받기

### 가장 간단한 방법: GitHub ZIP 다운로드
1. GitHub에서 저장소를 엽니다.
2. 초록색 **Code** 버튼을 클릭하고 **Download ZIP**을 선택합니다.
3. ZIP 파일의 압축을 편리한 폴더(예: `문서` 또는 `바탕화면`)에 풉니다.
4. 압축을 푼 폴더 최상위에 `Cargo.toml` 파일이 있는지 확인합니다.

### 반복 업데이트 방법: Git Clone
Git이 설치되어 있다면 다음을 실행합니다:
```bash
git clone https://github.com/SaehwanPark/vital-margin.git
cd vital-margin
```
추후 업데이트할 때는 저장소 폴더 안에서 `git pull`만 실행하면 됩니다.

---

## 3. 저장소 폴더 열기

터미널을 열고 `Cargo.toml`이 있는 디렉터리로 이동합니다:

- **macOS / Linux:** 터미널을 열고 `cd ` (뒤에 공백 포함)를 입력한 뒤, 폴더를 터미널 창으로 끌어다 놓고 Enter를 누릅니다.
- **Windows PowerShell:** PowerShell을 열고 `Set-Location ` (뒤에 공백 포함)을 입력한 뒤, 폴더를 창으로 끌어다 놓고 Enter를 누릅니다.

올바른 폴더에 있는지 확인합니다:
```bash
# macOS/Linux
ls Cargo.toml

# Windows PowerShell
Get-Item Cargo.toml
```

---

## 4. 컴파일 및 플레이

### 권장: 라이브 브라우저 GUI
저장소 루트 폴더에서 라이브 GUI를 실행합니다:

```bash
cargo run --bin vital-margin-gui
```

해당 터미널 창을 열어 둔 채 기다립니다. 컴파일이 완료되면 다음 주소가 출력됩니다:
```text
Vital Margin GUI: http://127.0.0.1:7878
```
Chromium 브라우저에서 `http://127.0.0.1:7878`을 엽니다. 상단의 **Language** 선택기에서 **한국어**를 선택한 뒤, **안정화 튜토리얼**(`stabilization-v1`)과 시드 `42`를 고르고 **선택한 세션 시작**을 클릭하세요!

### 대안: 대화형 터미널 CLI
터미널에서 직접 플레이하려면 다음을 실행합니다:

```bash
cargo run -- --lang ko
```
안정화 튜토리얼(`stabilization-v1`)을 위해 Enter(또는 `1`), 초보자 안내 모드를 위해 `b`, 기본 시드 `42`를 위해 Enter를 누르세요. (실행 중에도 언제든 `lang ko` 또는 `lang en`을 입력해 언어를 전환할 수 있습니다.)

---

## 🛑 종료 및 업데이트

- **게임 종료:** Cargo가 실행 중인 터미널로 돌아가 **Ctrl-C**(macOS에서는 Control-C)를 누릅니다. CLI에서는 `q`, `quit`, 또는 `exit`를 입력합니다.
- **업데이트:**
  - *Git 사용자:* 호스트를 중지하고 `git pull`을 실행한 뒤 `cargo run`으로 다시 시작합니다.
  - *ZIP 사용자:* 최신 ZIP을 내려받아 새 폴더에 압축을 풀고 그 폴더에서 실행합니다.

### 저장된 체크포인트
체크포인트는 로컬 체크아웃 폴더에 호스트가 저장합니다. 폴더를 옮기기 전에 GUI의 **호스트 체크포인트 저장** 및 **저장된 체크포인트 찾기** 기능을 확인하세요. 세션 상태는 브라우저가 아닌 호스트가 관리합니다.

---

## ❓ 자주 묻는 질문 (FAQ)

### `cargo` 또는 `git`을 찾을 수 없습니다
[rustup.rs](https://rustup.rs)에서 Rust를, [git-scm.com/downloads](https://git-scm.com/downloads)에서 Git을 설치한 뒤 터미널 창을 닫았다가 새로 열어 PATH 변경 사항을 반영하세요.

### “could not find `Cargo.toml`” 오류가 발생합니다
저장소 디렉터리에 있지 않은 상태입니다. `cd` 또는 `Set-Location`을 사용해 `Cargo.toml`이 위치한 폴더로 이동하세요.

### 첫 컴파일이 몇 분 정도 걸립니다
정상입니다. 첫 빌드 시 Cargo가 필요한 모든 Rust 라이브러리를 내려받아 컴파일합니다. 이후 실행에서는 캐시된 빌드 결과를 사용하므로 몇 초 만에 시작됩니다.

### 브라우저에 "연결이 거부됨(Connection Refused)"이 표시됩니다
Rust GUI 호스트가 아직 컴파일 중이거나 중지된 상태입니다. 터미널에서 `cargo run --bin vital-margin-gui`가 실행 중인지 확인하세요.

### "Address already in use (port 7878)" 오류가 발생합니다
이미 실행 중인 GUI 인스턴스를 종료하거나 다른 포트로 실행하세요:
```bash
cargo run --bin vital-margin-gui -- --bind 127.0.0.1:8787
```
그다음 `http://127.0.0.1:8787`을 엽니다.

### `gui/index.html`을 직접 열었더니 모의 데이터가 보입니다
HTML 파일을 직접 열면 Rust 시뮬레이션 엔진 없이 정적 데모 픽스처만 실행됩니다. 항상 `cargo run --bin vital-margin-gui`로 실행하고 출력된 `http://127.0.0.1:7878` URL로 접속하세요.

---

## 📖 다음 단계

- [GUI 모드 플레이 가이드](gui-how-to-play.md)
- [CLI 모드 플레이 가이드](how-to-play.md)
- [전략 및 메커니즘 가이드](strategy-and-mechanics.md)
- [핵심 용어집](../reference/glossary.md)
