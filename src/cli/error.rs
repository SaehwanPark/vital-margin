use crate::i18n::t;
use crate::model::CliError;

pub fn describe_cli_error(error: &CliError) -> String {
  match error {
    CliError::InvalidPlayModeChoice(choice) => t(
      &format!("play mode '{choice}' is not available; use Enter, i, b, 1, 2, or 3"),
      &format!(
        "플레이 모드 '{choice}'을(를) 사용할 수 없습니다. Enter, i, b, 1, 2, 3 중 하나를 입력하세요"
      ),
    )
    .to_string(),
    CliError::InvalidSeed(seed) => t(
      &format!("seed '{seed}' is not a valid unsigned integer"),
      &format!("시드 '{seed}'은(는) 올바른 양의 정수가 아닙니다"),
    )
    .to_string(),
    CliError::InvalidResumeChoice(choice) => t(
      &format!("resume choice '{choice}' is not available; use r or n"),
      &format!("이어하기 선택 '{choice}'을(를) 사용할 수 없습니다. r 또는 n을 입력하세요"),
    )
    .to_string(),
    CliError::InvalidCampaignChoice(choice) => t(
      &format!("campaign '{choice}' is not available; use Enter, 1, 2, or 3"),
      &format!("캠페인 '{choice}'을(를) 사용할 수 없습니다. Enter, 1, 2, 3 중 하나를 입력하세요"),
    )
    .to_string(),
    CliError::InvalidDifficultyChoice(choice) => t(
      &format!("difficulty '{choice}' is not available; use Enter, 1, 2, 3, or 4"),
      &format!(
        "난이도 '{choice}'을(를) 사용할 수 없습니다. Enter, 1, 2, 3, 4 중 하나를 입력하세요"
      ),
    )
    .to_string(),
    CliError::InvalidCommandInput(message) => message.clone(),
    CliError::InvalidStrategyPlan(error) => t(
      &format!("selected strategy is internally invalid: {error:?}"),
      &format!("선택한 전략이 내부적으로 유효하지 않습니다: {error:?}"),
    )
    .to_string(),
    CliError::InvalidInteractiveCommand(error) => t(
      &format!("command is invalid for this turn: {error:?}"),
      &format!("이번 턴에 유효하지 않은 명령입니다: {error:?}"),
    )
    .to_string(),
    CliError::SessionSaveFailed(message) => {
      format!("{}: {message}", t("session save failed", "세션 저장 실패"))
    }
    CliError::ScenarioLoadFailed(message) => {
      format!(
        "{}: {message}",
        t("scenario load failed", "시나리오 로드 실패")
      )
    }
    CliError::InputUnavailable => t(
      "could not read input from standard input",
      "표준 입력에서 데이터를 읽을 수 없습니다",
    )
    .to_string(),
  }
}
