use crate::i18n::t;
use crate::model::WorldState;

use super::super::strategy::strategy_plan;
use super::print::{print_pre_run_dashboard, print_strategy_previews};

pub fn print_pre_run_briefing(state: &WorldState) {
  print_pre_run_dashboard(&executive_dashboard(state));
  print_strategy_previews(&strategy_previews());
}

pub fn executive_dashboard(state: &WorldState) -> Vec<String> {
  vec![
    t("Executive dashboard", "경영 대시보드").to_string(),
    t(
      &format!(
        "  Cash {cash}, staffed beds {staffed_beds}, access {access}, quality {quality}",
        cash = state.cash,
        staffed_beds = state.staffed_beds,
        access = state.access_index,
        quality = state.quality_index
      ),
      &format!(
        "  현금 {cash}, 가용 병상 {staffed_beds}, 접근성 {access}, 질 지표 {quality}",
        cash = state.cash,
        staffed_beds = state.staffed_beds,
        access = state.access_index,
        quality = state.quality_index
      ),
    )
    .to_string(),
    t(
      &format!(
        "  Workforce trust {workforce}, community trust {community}, commercial rate {rate}, policy pressure {policy}",
        workforce = state.workforce_trust,
        community = state.community_trust,
        rate = state.commercial_rate,
        policy = state.policy_pressure
      ),
      &format!(
        "  인력 신뢰 {workforce}, 지역사회 신뢰 {community}, 민간 수가 {rate}, 정책 압박 {policy}",
        workforce = state.workforce_trust,
        community = state.community_trust,
        rate = state.commercial_rate,
        policy = state.policy_pressure
      ),
    )
    .to_string(),
    t(
      "  Observation note: reported access and quality may differ from true conditions during play",
      "  관측 참고: 플레이 중 보고된 접근성과 질 지표는 실제 상태와 다를 수 있습니다",
    )
    .to_string(),
  ]
}

pub fn strategy_previews() -> Vec<String> {
  [
    crate::model::StrategyPath::AccessStabilization,
    crate::model::StrategyPath::FiscalCaution,
    crate::model::StrategyPath::AggressiveBargaining,
  ]
  .iter()
  .enumerate()
  .map(|(index, choice)| {
    let plan = strategy_plan(*choice);
    format!(
      "  {}. {}: {}",
      index + 1,
      plan.name,
      describe_strategy_commitments(&plan)
    )
  })
  .collect()
}

pub fn describe_strategy_commitments(plan: &crate::model::StrategyPlan) -> String {
  let commitments = strategy_commitments(plan);
  let total_spend = commitments.capital_spend
    + commitments.advocacy_spend
    + commitments.retention_spend
    + commitments.coalition_investment
    + commitments.defensive_capital_commitment;
  let total_commitment = commitments.access_commitment
    + commitments.schedule_relief_commitment
    + commitments.shared_access_commitment
    + commitments.access_posture;

  t(
    &format!(
      "adds {staffed_beds} staffed beds, requests commercial rate {requested_commercial_rate}, spends {total_spend} total resource units, and commits {total_commitment} access/workforce/coalition units",
      staffed_beds = commitments.staffed_beds,
      requested_commercial_rate = commitments.requested_commercial_rate,
    ),
    &format!(
      "가용 병상 {staffed_beds}개 추가, 민간 수가 {requested_commercial_rate} 요구, 총 자원 {total_spend}단위 지출, 접근성·인력·연합 {total_commitment}단위 약속",
      staffed_beds = commitments.staffed_beds,
      requested_commercial_rate = commitments.requested_commercial_rate,
    ),
  )
  .to_string()
}

pub fn strategy_commitments(
  plan: &crate::model::StrategyPlan,
) -> crate::model::StrategyCommitments {
  use crate::model::PlayerCommand;

  let &PlayerCommand::StabilizeAccess {
    add_staffed_beds,
    capital_spend,
    requested_commercial_rate,
  } = &plan.first_command
  else {
    panic!("strategy preview expects a capacity command first");
  };

  let &PlayerCommand::RespondToStateAccessMandate {
    advocacy_spend,
    access_commitment,
  } = &plan.second_command
  else {
    panic!("strategy preview expects a policy response command second");
  };

  let &PlayerCommand::RespondToWorkforcePressure {
    retention_spend,
    schedule_relief_commitment,
  } = &plan.third_command
  else {
    panic!("strategy preview expects a workforce response command third");
  };

  let &PlayerCommand::JoinRegionalAccessCoalition {
    coalition_investment,
    shared_access_commitment,
  } = &plan.fourth_command
  else {
    panic!("strategy preview expects a coalition command fourth");
  };

  let &PlayerCommand::RespondToCompetitorCapacityMove {
    defensive_capital_commitment,
    access_posture,
  } = &plan.fifth_command
  else {
    panic!("strategy preview expects a competitor response command fifth");
  };

  crate::model::StrategyCommitments {
    staffed_beds: add_staffed_beds,
    capital_spend,
    requested_commercial_rate,
    advocacy_spend,
    access_commitment,
    retention_spend,
    schedule_relief_commitment,
    coalition_investment,
    shared_access_commitment,
    defensive_capital_commitment,
    access_posture,
  }
}
