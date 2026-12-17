use crate::i18n::t;
use crate::model::{DEFAULT_SEED, PlayerCommand, Ruleset};

use super::style::{self, EMOJI_BRIEFING};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptContext {
  ResumeChoice,
  Campaign,
  Difficulty,
  PlayMode,
  Seed,
  TurnCommand { turn: u32 },
  BeginnerTurn { turn: u32 },
  ReplayExport,
  ValidationDemo,
  CompetitiveCommand,
}

pub fn global_commands_footer(context: PromptContext) -> Vec<String> {
  let line = match context {
    PromptContext::ResumeChoice => t(
      "Global: r → resume · n → start over · lang ko/en · ?/help · q/quit/exit",
      "전역: r → 이어하기 · n → 새로 시작 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::Campaign => t(
      "Global: Enter/1 → stabilization · 2/c/C → competitive · 3/a/A → affiliation · lang ko/en · ?/help · q/quit/exit",
      "전역: Enter/1 → 안정화 · 2/c/C → 경쟁 시장 · 3/a/A → 지역 제휴 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::Difficulty => t(
      "Global: Enter/2 → normal · 1/3/4 → other tiers · lang ko/en · ?/help · q/quit/exit",
      "전역: Enter/2 → 보통 · 1/3/4 → 다른 난이도 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::PlayMode => t(
      "Global: Enter/i → interactive · b → beginner · 1/2/3 → presets · lang ko/en · ?/help · q/quit/exit",
      "전역: Enter/i → 대화형 · b → 초보자 · 1/2/3 → 프리셋 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::Seed => t(
      &format!("Global: Enter → default seed ({DEFAULT_SEED}) · lang ko/en · ?/help · q/quit/exit"),
      &format!("전역: Enter → 기본 시드 ({DEFAULT_SEED}) · lang en/ko · ?/help · q/quit/exit"),
    )
    .to_string(),
    PromptContext::TurnCommand { .. } => t(
      "Global: Enter → defaults · lang ko/en · ?/help · q/quit/exit",
      "전역: Enter → 기본값 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::BeginnerTurn { .. } => t(
      "Global: 1/2/3 → choose option · lang ko/en · ?/help · q/quit/exit",
      "전역: 1/2/3 → 선택지 고르기 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::ReplayExport => t(
      "Global: Enter → skip export · lang ko/en · ?/help · q/quit/exit",
      "전역: Enter → 내보내기 건너뛰기 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::ValidationDemo => t(
      "Global: 1–5 → preset batch · Enter → skip · lang ko/en · ?/help · q/quit/exit",
      "Global: 1–5 → 프리셋 배치 · Enter → 건너뛰기 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
    PromptContext::CompetitiveCommand => t(
      "Global: Enter → fallback batch · lang ko/en · ?/help · q/quit/exit",
      "전역: Enter → 기본 배치 · lang en/ko · ?/help · q/quit/exit",
    )
    .to_string(),
  };

  vec![
    style::subsection(t("Global commands", "전역 명령")),
    format!("  {line}"),
  ]
}

pub fn resume_choice_prompt_lines() -> Vec<String> {
  vec![
    style::section_heading(
      style::EMOJI_STRATEGY,
      t("Saved session found", "저장된 세션을 찾았습니다"),
    ),
    style::label_value(
      t("Resume", "이어하기"),
      t(
        "r — continue where you left off",
        "r — 마지막 진행 지점부터 계속",
      ),
    ),
    style::label_value(
      t("Start over", "새로 시작"),
      t(
        "n — delete autosave and begin fresh",
        "n — 자동 저장을 삭제하고 새로 시작",
      ),
    ),
  ]
}

pub fn competitive_resume_choice_prompt_lines() -> Vec<String> {
  vec![
    style::section_heading(
      style::EMOJI_STRATEGY,
      t(
        "Saved competitive campaign found",
        "저장된 경쟁 캠페인을 찾았습니다",
      ),
    ),
    style::label_value(
      t("Resume", "이어하기"),
      t(
        "r — continue where you left off",
        "r — 마지막 진행 지점부터 계속",
      ),
    ),
    style::label_value(
      t("Start over", "새로 시작"),
      t(
        "n — delete autosave and begin fresh",
        "n — 자동 저장을 삭제하고 새로 시작",
      ),
    ),
  ]
}

pub fn campaign_menu_lines() -> Vec<String> {
  vec![
    style::section_heading(style::EMOJI_STRATEGY, t("Choose campaign", "캠페인 선택")),
    style::dim(t(
      "  Enter or 1 → Regional stabilization demo (five-turn playable)",
      "  Enter 또는 1 → 지역 안정화 튜토리얼 (5턴 플레이)",
    )),
    style::dim(t(
      "  2 or c → Competitive regional market (24-month campaign)",
      "  2 또는 c → 경쟁 지역 시장 (24개월 캠페인)",
    )),
    style::dim(t(
      "  3 or a → Regional affiliation decision (six-stage scenario)",
      "  3 또는 a → 지역 제휴 의사결정 (6단계 시나리오)",
    )),
  ]
}

pub fn difficulty_menu_lines() -> Vec<String> {
  vec![
    style::section_heading(style::EMOJI_STRATEGY, t("Choose difficulty", "난이도 선택")),
    style::option_line(
      "1",
      t("Easy", "쉬움"),
      t(
        "1 AI rival · 4 AP/month (Rivals: 40 cash / 5 PC, Conservative)",
        "AI 경쟁자 1곳 · 월 4 AP (경쟁자: 현금 40 / 정치자본 5, 보수적)",
      ),
    ),
    style::option_line(
      "2",
      t("Normal", "보통"),
      t(
        "2 AI rivals · 3 AP/month (Rivals: 60 cash / 8 PC, Moderate) (default)",
        "AI 경쟁자 2곳 · 월 3 AP (경쟁자: 현금 60 / 정치자본 8, 중도) (기본값)",
      ),
    ),
    style::option_line(
      "3",
      t("Hard", "어려움"),
      t(
        "3 AI rivals · 3 AP/month (Rivals: 80 cash / 12 PC, Aggressive)",
        "AI 경쟁자 3곳 · 월 3 AP (경쟁자: 현금 80 / 정치자본 12, 공격적)",
      ),
    ),
    style::option_line(
      "4",
      t("Expert", "전문가"),
      t(
        "4 AI rivals · 2 AP/month (Rivals: 100 cash / 15 PC, Aggressive)",
        "AI 경쟁자 4곳 · 월 2 AP (경쟁자: 현금 100 / 정치자본 15, 공격적)",
      ),
    ),
  ]
}

pub fn play_mode_menu_lines() -> Vec<String> {
  vec![
    style::section_heading(
      style::EMOJI_STRATEGY,
      t("Choose play mode", "플레이 모드 선택"),
    ),
    style::dim(t(
      "  Enter or i → Interactive (standard)",
      "  Enter 또는 i → 대화형 (표준)",
    )),
    style::dim(t(
      "  b → Beginner (guided multiple choice)",
      "  b → 초보자 (안내형 객관식)",
    )),
    style::option_line(
      "1",
      t("Access stabilization", "접근성 안정화"),
      t("preset strategy path", "프리셋 전략 경로"),
    ),
    style::option_line(
      "2",
      t("Fiscal caution", "재정 신중"),
      t("preset strategy path", "프리셋 전략 경로"),
    ),
    style::option_line(
      "3",
      t("Aggressive bargaining", "공격적 협상"),
      t("preset strategy path", "프리셋 전략 경로"),
    ),
  ]
}

pub fn seed_prompt_lines() -> Vec<String> {
  vec![
    style::subsection(t("Run seed", "실행 시드")),
    style::label_value(
      t("Enter a positive integer", "양의 정수를 입력하세요"),
      t(
        &format!("or press Enter for default {DEFAULT_SEED}"),
        &format!("또는 Enter를 눌러 기본값 {DEFAULT_SEED} 사용"),
      ),
    ),
  ]
}

pub fn replay_export_prompt_lines() -> Vec<String> {
  vec![
    style::section_heading(
      style::EMOJI_EXPORT,
      t(
        "Export replay artifact?",
        "리플레이 아티팩트를 내보내시겠습니까?",
      ),
    ),
    style::label_value(
      t("Path", "경로"),
      t(
        "enter a file path, or press Enter to skip",
        "파일 경로를 입력하거나 Enter를 눌러 건너뛰세요",
      ),
    ),
  ]
}

pub fn turn_command_prompt(
  turn_number: u32,
  ruleset: &Ruleset,
  default_command: &PlayerCommand,
) -> Vec<String> {
  let (title, field_lines) = turn_field_lines(turn_number, ruleset);
  let mut lines = vec![style::section_heading(
    EMOJI_BRIEFING,
    t(
      &format!("Turn {turn_number} — {title}"),
      &format!("{turn_number}턴 — {title}"),
    ),
  )];

  lines.push(style::subsection(t(
    "Enter integers (space-separated):",
    "정수를 공백으로 구분해 입력하세요:",
  )));
  lines.extend(field_lines);
  lines.push(String::new());
  lines.push(style::subsection(t("Defaults", "기본값")));
  lines.push(format!("  {}", default_command_values(default_command)));

  lines
}

fn turn_field_lines(turn_number: u32, ruleset: &Ruleset) -> (&'static str, Vec<String>) {
  match turn_number {
    1 => (
      t(
        "Capacity and payer posture",
        "병상 역량 및 보험자 협상 태세",
      ),
      vec![
        field_line(
          "staffed_beds",
          t("beds to add (>0)", "추가할 가용 병상 수 (>0)"),
          None,
        ),
        field_line(
          "capital_spend",
          t("$ spend", "자본 지출 ($)"),
          Some(format!("0–{}", ruleset.max_capital_spend)),
        ),
        field_line(
          "requested_rate",
          t("commercial rate bid", "민간 보험 수가 요구안"),
          None,
        ),
      ],
    ),
    2 => (
      t("State access mandate", "주정부 접근성 의무 명령"),
      vec![
        field_line(
          "advocacy_spend",
          t("$ spend", "대외 옹호 지출 ($)"),
          Some(format!("0–{}", ruleset.max_advocacy_spend)),
        ),
        field_line(
          "access_commitment",
          t("access units", "접근성 약속 단위"),
          Some(">0".to_string()),
        ),
      ],
    ),
    3 => (
      t("Workforce pressure", "인력 압박"),
      vec![
        field_line(
          "retention_spend",
          t("$ spend", "인력 유지 지출 ($)"),
          Some(format!("0–{}", ruleset.max_retention_spend)),
        ),
        field_line(
          "schedule_relief",
          t("schedule relief units", "근무 일정 완화 단위"),
          Some(format!("1–{}", ruleset.max_schedule_relief_commitment)),
        ),
      ],
    ),
    4 => (
      t("Regional access coalition", "지역 접근성 연합"),
      vec![
        field_line(
          "coalition_investment",
          t("$ investment", "연합 투자금 ($)"),
          Some(format!("0–{}", ruleset.max_coalition_investment)),
        ),
        field_line(
          "shared_access_commitment",
          t("shared access units", "공동 접근성 약속 단위"),
          Some(format!("1–{}", ruleset.max_shared_access_commitment)),
        ),
      ],
    ),
    5 => (
      t("Competitor capacity", "경쟁자 병상 확장 대응"),
      vec![
        field_line(
          "defensive_capital",
          t("$ defensive capital", "방어적 자본 투자 ($)"),
          Some(format!("0–{}", ruleset.max_defensive_capital_commitment)),
        ),
        field_line(
          "access_posture",
          t("access posture units", "접근성 태세 단위"),
          Some(format!("1–{}", ruleset.max_access_posture)),
        ),
      ],
    ),
    _ => (t("Unknown turn", "알 수 없는 턴"), vec![]),
  }
}

fn field_line(name: &str, description: &str, range: Option<String>) -> String {
  let range_suffix = range.map(|value| format!(" ({value})")).unwrap_or_default();

  if style::styling_enabled() {
    format!(
      "  {}  {}{}",
      style::accent(&format!("{name:<24}")),
      style::dim(description),
      style::dim(&range_suffix)
    )
  } else {
    format!("  {name:<24}  {description}{range_suffix}")
  }
}

fn default_command_values(command: &PlayerCommand) -> String {
  match command {
    PlayerCommand::StabilizeAccess {
      add_staffed_beds,
      capital_spend,
      requested_commercial_rate,
    } => format!("{add_staffed_beds} {capital_spend} {requested_commercial_rate}"),
    PlayerCommand::RespondToStateAccessMandate {
      advocacy_spend,
      access_commitment,
    } => format!("{advocacy_spend} {access_commitment}"),
    PlayerCommand::RespondToWorkforcePressure {
      retention_spend,
      schedule_relief_commitment,
    } => format!("{retention_spend} {schedule_relief_commitment}"),
    PlayerCommand::JoinRegionalAccessCoalition {
      coalition_investment,
      shared_access_commitment,
    } => format!("{coalition_investment} {shared_access_commitment}"),
    PlayerCommand::RespondToCompetitorCapacityMove {
      defensive_capital_commitment,
      access_posture,
    } => format!("{defensive_capital_commitment} {access_posture}"),
  }
}

pub fn format_command_prompt(
  turn_number: u32,
  ruleset: &Ruleset,
  default_command: &PlayerCommand,
) -> String {
  let mut lines = turn_command_prompt(turn_number, ruleset, default_command);
  lines.extend(global_commands_footer(PromptContext::TurnCommand {
    turn: turn_number,
  }));
  lines.join("\n")
}
