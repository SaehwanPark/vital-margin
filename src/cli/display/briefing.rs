use crate::actors::describe_actor_decision;
use crate::i18n::{cli_language, t};
use crate::model::{Observation, Transition, WorldState};

pub fn turn_executive_briefing(
  prior: &WorldState,
  observation: &Observation,
  turn_number: u32,
) -> Vec<String> {
  let mut lines = vec![
    t(
      &format!("Turn {turn_number} executive briefing"),
      &format!("{turn_number}턴 경영 브리핑"),
    )
    .to_string(),
    t(
      &format!(
        "  Cash {}, policy pressure {}, workforce trust {}, community trust {}",
        prior.cash, prior.policy_pressure, prior.workforce_trust, prior.community_trust
      ),
      &format!(
        "  현금 {}, 정책 압박 {}, 인력 신뢰 {}, 지역사회 신뢰 {}",
        prior.cash, prior.policy_pressure, prior.workforce_trust, prior.community_trust
      ),
    )
    .to_string(),
    t(
      &format!(
        "  Reported access {}, quality {}, policy briefing: {}",
        observation.reported_access_index,
        observation.reported_quality_index,
        observation.policy_briefing
      ),
      &format!(
        "  보고된 접근성 {}, 질 지표 {}, 정책 브리핑: {}",
        observation.reported_access_index,
        observation.reported_quality_index,
        observation.policy_briefing
      ),
    )
    .to_string(),
  ];

  if observation.prior_access_revision != 0 {
    lines.push(
      t(
        &format!(
          "  Prior access measurement revision: {}",
          observation.prior_access_revision
        ),
        &format!(
          "  이전 접근성 측정 수정치: {}",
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
          "  Market competition briefing: {}",
          observation.market_competition_briefing
        ),
        &format!(
          "  시장 경쟁 브리핑: {}",
          observation.market_competition_briefing
        ),
      )
      .to_string(),
    );
  }

  lines
}

pub fn turn_resolution_summary(transition: &Transition) -> Vec<String> {
  let decision_desc = describe_actor_decision(&transition.actor_decision.decision);
  let _ = cli_language();
  vec![
    t(
      &format!("Turn {} resolved: {}", transition.next.turn, decision_desc),
      &format!("{}턴 처리 완료: {}", transition.next.turn, decision_desc),
    )
    .to_string(),
    format!(
      "  {} — {}",
      transition.actor_decision.actor, transition.actor_decision.rationale
    ),
    format!(
      "  {}: {}",
      t("State hash", "상태 해시"),
      transition.state_hash
    ),
  ]
}
