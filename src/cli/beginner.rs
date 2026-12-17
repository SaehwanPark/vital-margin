use crate::i18n::t;
use crate::model::{Observation, PlayerCommand, Ruleset, StrategyPath, WorldState};

use super::display::style;
use super::strategy::strategy_plan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeginnerOption {
  pub label: &'static str,
  pub pros: &'static str,
  pub cons: &'static str,
  pub tradeoff: &'static str,
  pub recommendability: &'static str,
  pub command: PlayerCommand,
}

pub fn beginner_options(turn: u32) -> [BeginnerOption; 3] {
  [
    option_for_turn(StrategyPath::AccessStabilization, turn),
    option_for_turn(StrategyPath::FiscalCaution, turn),
    option_for_turn(StrategyPath::AggressiveBargaining, turn),
  ]
}

pub fn format_beginner_menu(
  turn: u32,
  _state: &WorldState,
  _observation: &Observation,
  _ruleset: &Ruleset,
) -> Vec<String> {
  let mut lines = vec![style::section_heading(
    style::EMOJI_BRIEFING,
    t(
      &format!("Turn {turn} — choose an option"),
      &format!("{turn}턴 — 선택지를 고르세요"),
    ),
  )];

  for (index, option) in beginner_options(turn).iter().enumerate() {
    lines.push(String::new());
    lines.push(style::option_line(
      &(index + 1).to_string(),
      option.label,
      option.recommendability,
    ));
    lines.push(format!("    {}: {}", t("Pros", "장점"), option.pros));
    lines.push(format!("    {}: {}", t("Cons", "단점"), option.cons));
    lines.push(format!(
      "    {}: {}",
      t("Trade-off", "상충관계"),
      option.tradeoff
    ));
  }

  lines.push(String::new());
  lines.push(style::subsection(t(
    "Enter 1, 2, or 3",
    "1, 2, 또는 3을 입력하세요",
  )));
  lines
}

pub fn parse_beginner_choice(input: &str, turn: u32) -> Result<PlayerCommand, String> {
  let trimmed = input.trim();
  if trimmed.is_empty() {
    return Err(t("enter 1, 2, or 3", "1, 2, 또는 3을 입력하세요").to_string());
  }

  let choice = trimmed.parse::<usize>().map_err(|_| {
    t(
      &format!("'{trimmed}' is not a valid option"),
      &format!("'{trimmed}'은(는) 올바른 선택지가 아닙니다"),
    )
    .to_string()
  })?;

  if !(1..=3).contains(&choice) {
    return Err(
      t(
        &format!("option {choice} is not available; use 1, 2, or 3"),
        &format!("{choice}번 선택지는 사용할 수 없습니다. 1, 2, 3 중 하나를 입력하세요"),
      )
      .to_string(),
    );
  }

  Ok(beginner_options(turn)[choice - 1].command.clone())
}

fn option_for_turn(path: StrategyPath, turn: u32) -> BeginnerOption {
  let plan = strategy_plan(path);
  let (label, pros, cons, tradeoff, recommendability, command) = match (path, turn) {
    (StrategyPath::AccessStabilization, 1) => (
      t("Balanced capacity build", "균형 잡힌 병상 확충"),
      t(
        "Adds meaningful beds and spend; moderate rate bid",
        "의미 있는 병상과 투자를 추가하고, 적절한 수가를 요구합니다",
      ),
      t(
        "Uses more cash than cautious paths",
        "신중한 경로보다 현금을 더 많이 사용합니다",
      ),
      t("Access gains vs reserves", "접근성 개선 vs 현금 유보"),
      t("Recommended", "권장"),
      plan.first_command.clone(),
    ),
    (StrategyPath::FiscalCaution, 1) => (
      t("Measured expansion", "절제된 확장"),
      t(
        "Preserves more cash; still adds beds",
        "현금을 더 많이 보존하면서도 병상을 추가합니다",
      ),
      t(
        "Smaller access lift; less leverage for payer talks",
        "접근성 개선 폭이 작고 보험자 협상 지렛대가 약합니다",
      ),
      t(
        "Fiscal buffer vs access pace",
        "재정 완충 vs 접근성 개선 속도",
      ),
      t("Situational", "상황별 선택"),
      plan.first_command.clone(),
    ),
    (StrategyPath::AggressiveBargaining, 1) => (
      t("Lean operations, hard bargain", "긴축 운영 및 강경 협상"),
      t(
        "Minimal capital spend; high rate bid",
        "자본 지출을 최소화하고 높은 수가를 요구합니다",
      ),
      t(
        "Little capacity added; weak visible leverage for a high rate ask",
        "병상 확충이 적고 높은 수가 요구를 뒷받침할 가시적 지렛대가 약합니다",
      ),
      t(
        "Revenue ambition vs relationship risk",
        "수익 확대 vs 관계 악화 위험",
      ),
      t("High risk", "고위험"),
      plan.first_command.clone(),
    ),
    (StrategyPath::AccessStabilization, 2) => (
      t("Credible mandate response", "신뢰할 수 있는 의무 대응"),
      t(
        "Solid advocacy and access commitment",
        "견실한 대외 옹호와 접근성 약속을 제시합니다",
      ),
      t(
        "Meaningful advocacy spend",
        "상당한 대외 옹호 지출이 필요합니다",
      ),
      t("Policy relief vs cash", "정책 압박 완화 vs 현금"),
      t("Recommended", "권장"),
      plan.second_command.clone(),
    ),
    (StrategyPath::FiscalCaution, 2) => (
      t("Measured compliance", "절제된 준수"),
      t("Lower advocacy spend", "대외 옹호 지출을 낮춥니다"),
      t(
        "May leave policy pressure elevated",
        "정책 압박이 높은 상태로 남을 수 있습니다",
      ),
      t("Cost control vs scrutiny", "비용 통제 vs 규제 감시"),
      t("Situational", "상황별 선택"),
      plan.second_command.clone(),
    ),
    (StrategyPath::AggressiveBargaining, 2) => (
      t("Minimal engagement", "최소 대응"),
      t("Lowest advocacy spend", "대외 옹호 지출이 가장 적습니다"),
      t(
        "Weak access signal to regulators",
        "규제 당국에 약한 접근성 신호를 줍니다",
      ),
      t("Savings vs oversight risk", "비용 절감 vs 감독 리스크"),
      t("High risk", "고위험"),
      plan.second_command.clone(),
    ),
    (StrategyPath::AccessStabilization, 3) => (
      t("Workforce stabilization", "인력 안정화"),
      t(
        "Strong retention and schedule relief",
        "강력한 인력 유지 투자와 근무 일정 완화",
      ),
      t("Higher spend", "높은 지출"),
      t("Trust recovery vs budget", "신뢰 회복 vs 예산"),
      t("Recommended", "권장"),
      plan.third_command.clone(),
    ),
    (StrategyPath::FiscalCaution, 3) => (
      t("Targeted retention", "선별적 인력 유지"),
      t("Moderate workforce investment", "중간 수준의 인력 투자"),
      t(
        "May not fully ease pressure",
        "인력 압박을 완전히 해소하지 못할 수 있습니다",
      ),
      t("Partial relief vs cost", "부분 완화 vs 비용"),
      t("Situational", "상황별 선택"),
      plan.third_command.clone(),
    ),
    (StrategyPath::AggressiveBargaining, 3) => (
      t("Defer workforce spending", "인력 지출 유보"),
      t("Preserves cash", "현금을 보존합니다"),
      t(
        "Low schedule relief risks labor friction",
        "낮은 근무 완화 수준은 노사 마찰 위험을 높입니다",
      ),
      t("Short-term savings vs trust", "단기 절감 vs 인력 신뢰"),
      t("High risk", "고위험"),
      plan.third_command.clone(),
    ),
    (StrategyPath::AccessStabilization, 4) => (
      t("Full coalition partner", "적극적 연합 파트너"),
      t(
        "Strong shared access signal",
        "강력한 공동 접근성 신호를 보냅니다",
      ),
      t("Higher coalition investment", "더 큰 연합 투자금"),
      t("Regional leverage vs spend", "지역 영향력 vs 지출"),
      t("Recommended", "권장"),
      plan.fourth_command.clone(),
    ),
    (StrategyPath::FiscalCaution, 4) => (
      t("Limited coalition role", "제한적 연합 참여"),
      t("Lower investment", "낮은 투자금"),
      t("Reduced coalition leverage", "연합 내 영향력이 줄어듭니다"),
      t("Participation vs cost", "참여 vs 비용"),
      t("Situational", "상황별 선택"),
      plan.fourth_command.clone(),
    ),
    (StrategyPath::AggressiveBargaining, 4) => (
      t("Token participation", "형식적 참여"),
      t("Minimal coalition spend", "최소한의 연합 지출"),
      t(
        "Partners may offer less support",
        "파트너들의 지지가 줄어들 수 있습니다",
      ),
      t("Visibility vs credibility", "외형적 참여 vs 신뢰성"),
      t("High risk", "고위험"),
      plan.fourth_command.clone(),
    ),
    (StrategyPath::AccessStabilization, 5) => (
      t("Defensive capacity match", "방어적 역량 대응"),
      t(
        "Solid defensive capital and access posture",
        "견실한 방어적 자본 투자 및 접근성 태세",
      ),
      t("Uses meaningful reserves", "상당한 유보금을 사용합니다"),
      t("Market position vs cash", "시장 지위 vs 현금"),
      t("Recommended", "권장"),
      plan.fifth_command.clone(),
    ),
    (StrategyPath::FiscalCaution, 5) => (
      t("Guarded response", "신중한 대응"),
      t("Moderate defensive spend", "적절한 수준의 방어 지출"),
      t(
        "May concede share if rival expands",
        "경쟁자가 확장하면 점유율을 내줄 수 있습니다",
      ),
      t("Selective defense vs cost", "선별적 방어 vs 비용"),
      t("Situational", "상황별 선택"),
      plan.fifth_command.clone(),
    ),
    (StrategyPath::AggressiveBargaining, 5) => (
      t("Minimal defense", "최소 방어"),
      t("Low capital commitment", "낮은 자본 투입"),
      t(
        "Vulnerable if rival accelerates",
        "경쟁자가 공세를 강화하면 취약합니다",
      ),
      t(
        "Cash preservation vs share loss",
        "현금 보존 vs 점유율 하락",
      ),
      t("High risk", "고위험"),
      plan.fifth_command.clone(),
    ),
    _ => panic!("beginner options support the five-turn demo only"),
  };

  BeginnerOption {
    label,
    pros,
    cons,
    tradeoff,
    recommendability,
    command,
  }
}

#[cfg(test)]
#[path = "beginner_tests.rs"]
mod beginner_tests;
