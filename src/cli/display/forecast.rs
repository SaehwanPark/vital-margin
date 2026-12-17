use crate::i18n::t;
use crate::model::{Observation, Ruleset, WorldState};

const ELEVATED_POLICY_PRESSURE_THRESHOLD: i32 = 50;
const MODERATE_POLICY_PRESSURE_THRESHOLD: i32 = 35;

pub fn turn_uncertainty_preview_header(turn_number: u32) -> String {
  t(
    &format!("Turn {turn_number} uncertainty preview"),
    &format!("{turn_number}턴 불확실성 미리보기"),
  )
  .to_string()
}

pub fn turn_uncertainty_preview(
  prior: &WorldState,
  observation: &Observation,
  turn_number: u32,
  ruleset: &Ruleset,
) -> Vec<String> {
  let mut lines = vec![
    t(
      &format!(
        "  Access outlook: reported {} (true access unknown); reports may be noisy or revised",
        observation.reported_access_index
      ),
      &format!(
        "  접근성 전망: 보고치 {} (실제 접근성 미공개); 보고에는 오차나 추후 수정이 있을 수 있습니다",
        observation.reported_access_index
      ),
    )
    .to_string(),
    t(
      &format!(
        "  Spend flexibility: ${} cash on hand; up to ${} spend bound this turn",
        prior.cash,
        max_spend_for_turn(turn_number, ruleset)
      ),
      &format!(
        "  지출 여력: 보유 현금 ${}; 이번 턴 최대 지출 한도 ${}",
        prior.cash,
        max_spend_for_turn(turn_number, ruleset)
      ),
    )
    .to_string(),
    t(
      &format!(
        "  Policy pressure: {} ({})",
        prior.policy_pressure,
        policy_pressure_label(prior.policy_pressure)
      ),
      &format!(
        "  정책 압박: {} ({})",
        prior.policy_pressure,
        policy_pressure_label(prior.policy_pressure)
      ),
    )
    .to_string(),
  ];

  if !observation.policy_briefing.is_empty() {
    lines.push(
      t(
        &format!(
          "  Policy briefing: {} (not a forecast of actor response)",
          observation.policy_briefing
        ),
        &format!(
          "  정책 브리핑: {} (행위자 반응 예측이 아님)",
          observation.policy_briefing
        ),
      )
      .to_string(),
    );
  }

  if observation.prior_access_revision != 0 {
    lines.push(
      t(
        &format!(
          "  Measurement note: prior-period access revision {} already on record",
          observation.prior_access_revision
        ),
        &format!(
          "  측정 참고: 전기 접근성 수정치 {}가 이미 기록되어 있습니다",
          observation.prior_access_revision
        ),
      )
      .to_string(),
    );
  }

  if !observation.market_competition_briefing.is_empty() {
    lines.push(
      t(
        &format!(
          "  Market context: {} (rival response unknown)",
          observation.market_competition_briefing
        ),
        &format!(
          "  시장 맥락: {} (경쟁자 반응 미공개)",
          observation.market_competition_briefing
        ),
      )
      .to_string(),
    );
  }

  lines
}

fn max_spend_for_turn(turn_number: u32, ruleset: &Ruleset) -> i32 {
  debug_assert!(
    (1..=5).contains(&turn_number),
    "turn_uncertainty_preview supports the five-turn demo only"
  );

  match turn_number {
    1 => ruleset.max_capital_spend,
    2 => ruleset.max_advocacy_spend,
    3 => ruleset.max_retention_spend,
    4 => ruleset.max_coalition_investment,
    5 => ruleset.max_defensive_capital_commitment,
    _ => 0,
  }
}

fn policy_pressure_label(pressure: i32) -> &'static str {
  // Prototype 0–100 scale; genesis policy_pressure is 30.
  if pressure >= ELEVATED_POLICY_PRESSURE_THRESHOLD {
    t("elevated", "높음")
  } else if pressure >= MODERATE_POLICY_PRESSURE_THRESHOLD {
    t("moderate", "보통")
  } else {
    t("lower", "낮음")
  }
}
