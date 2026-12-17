use crate::debrief::educational_debrief;
use crate::i18n::{cli_language, t};
use crate::model::{History, Ruleset};
use crate::replay::replay;

use super::print::{print_block, print_line};
use super::style::{
  self, EMOJI_DEBRIEF, EMOJI_SUCCESS, dim, label_value, section_heading, success,
};

pub fn print_interactive_results(seed: u64, history: &History, ruleset: &Ruleset) {
  let replayed = replay(history, ruleset).expect("interactive history should replay");
  let replay_matches = history
    .transitions
    .last()
    .is_some_and(|transition| replayed.final_state == transition.next);

  let mut lines = vec![
    section_heading(
      style::EMOJI_STRATEGY,
      t("Interactive session complete", "대화형 세션 완료"),
    ),
    label_value(t("Ruleset", "규칙 세트"), ruleset.version),
    label_value(t("Run seed", "실행 시드"), &seed.to_string()),
  ];

  if replay_matches {
    lines.push(success(&format!(
      "{EMOJI_SUCCESS} {}",
      t(
        "Replay final state matches committed state",
        "리플레이 최종 상태가 확정된 상태와 일치합니다"
      )
    )));
  } else {
    lines.push(label_value(
      t(
        "Replay final state matches committed state",
        "리플레이 최종 상태가 확정된 상태와 일치합니다",
      ),
      t("false", "불일치"),
    ));
  }

  lines.push(section_heading(
    EMOJI_DEBRIEF,
    t("Educational debrief", "교육용 사후 분석"),
  ));
  for line in educational_debrief(history) {
    lines.push(format!("  - {line}"));
  }

  print_block(&lines);
}

pub fn print_demo_styled_header(seed: u64, ruleset_version: &str) {
  print_block(&[
    section_heading(
      style::EMOJI_STRATEGY,
      t("Deterministic demo", "결정론적 데모"),
    ),
    label_value(t("Ruleset", "규칙 세트"), ruleset_version),
    label_value(t("Run seed", "실행 시드"), &seed.to_string()),
  ]);
}

pub fn print_demo_turn_separator() {
  print_line(&dim("────────────────────────────────────────"));
}

pub fn print_demo_actor_decision(actor: &str, decision: &str, rationale: &str) {
  print_line(&label_value(actor, &format!("{decision} ({rationale})")));
}

pub fn print_demo_event(actor: &str, description: &str) {
  print_line(&format!("  - {}: {}", dim(actor), description));
}

pub fn print_demo_effect(source: &str, metric: &str, delta: i32) {
  let _ = cli_language();
  print_line(t(
    &format!("  - {} changed {} by {}", dim(source), metric, delta),
    &format!("  - {}: {} 변화량 {}", dim(source), metric, delta),
  ));
}

pub fn print_demo_replay_footer(replay_matches: bool) {
  if replay_matches {
    print_line(&success(&format!(
      "{EMOJI_SUCCESS} {}",
      t(
        "Replay final state matches committed state",
        "리플레이 최종 상태가 확정된 상태와 일치합니다"
      )
    )));
  } else {
    print_line(&label_value(
      t(
        "Replay final state matches committed state",
        "리플레이 최종 상태가 확정된 상태와 일치합니다",
      ),
      t("false", "불일치"),
    ));
  }
}

pub fn print_demo_debrief(history: &History) {
  let mut lines = vec![section_heading(
    EMOJI_DEBRIEF,
    t("Educational debrief", "교육용 사후 분석"),
  )];
  for line in educational_debrief(history) {
    lines.push(format!("  - {line}"));
  }
  print_block(&lines);
}
