use std::path::PathBuf;
use vital_margin::cli::{describe_cli_error, eprint_error, run};
use vital_margin::i18n::{Language, init_cli_language_from_env, set_cli_language, t};
use vital_margin::model::SessionOutcome;

fn main() {
  init_cli_language_from_env();
  let mut args = std::env::args().skip(1);
  let mut scenario_path = None;
  let mut show_help = false;

  while let Some(arg) = args.next() {
    match arg.as_str() {
      "-h" | "--help" => {
        show_help = true;
      }
      "-l" | "--lang" => {
        if let Some(lang_str) = args.next() {
          match Language::from_str_lossy(&lang_str) {
            Some(lang) => set_cli_language(lang),
            None => {
              eprintln!(
                "{}",
                t(
                  &format!("Error: Unsupported language '{lang_str}'. Use 'en' or 'ko'."),
                  &format!(
                    "오류: 지원하지 않는 언어 '{lang_str}'입니다. 'en' 또는 'ko'를 사용하세요."
                  ),
                )
              );
              std::process::exit(1);
            }
          }
        } else {
          eprintln!(
            "{}",
            t(
              "Error: --lang requires a language code ('en' or 'ko').",
              "오류: --lang 옵션에는 언어 코드('en' 또는 'ko')가 필요합니다.",
            )
          );
          std::process::exit(1);
        }
      }
      "-s" | "--scenario" => {
        if let Some(path_str) = args.next() {
          scenario_path = Some(PathBuf::from(path_str));
        } else {
          eprintln!(
            "{}",
            t(
              "Error: --scenario requires a path argument.",
              "오류: --scenario 옵션에는 경로 인수가 필요합니다.",
            )
          );
          std::process::exit(1);
        }
      }
      other => {
        eprintln!(
          "{}",
          t(
            &format!("Error: Unknown argument '{other}'. Use --help for usage."),
            &format!("오류: 알 수 없는 인수 '{other}'입니다. 사용법은 --help를 확인하세요."),
          )
        );
        std::process::exit(1);
      }
    }
  }

  if show_help {
    println!("{}", t("Vital Margin CLI", "Vital Margin CLI (한국어)"));
    println!(
      "{}",
      t(
        "Usage: vital-margin [OPTIONS]",
        "사용법: vital-margin [옵션]"
      )
    );
    println!();
    println!("{}", t("Options:", "옵션:"));
    println!(
      "{}",
      t(
        "  -s, --scenario <PATH>  Path to a custom TOML scenario file to load",
        "  -s, --scenario <PATH>  불러올 사용자 지정 TOML 시나리오 파일 경로"
      )
    );
    println!(
      "{}",
      t(
        "  -l, --lang <en|ko>     Display language (en or ko; also VITAL_MARGIN_LANG)",
        "  -l, --lang <en|ko>     표시 언어 (en 또는 ko; VITAL_MARGIN_LANG 환경 변수 지원)"
      )
    );
    println!(
      "{}",
      t(
        "  -h, --help             Print help information",
        "  -h, --help             도움말 출력"
      )
    );
    return;
  }

  match run(scenario_path) {
    Ok(SessionOutcome::Completed)
    | Ok(SessionOutcome::CompetitivePreview)
    | Ok(SessionOutcome::QuitSaved)
    | Ok(SessionOutcome::QuitNoSave) => {}
    Err(error) => {
      eprint_error(&format!(
        "{}: {}",
        t("Unable to run demo", "게임을 실행할 수 없습니다"),
        describe_cli_error(&error)
      ));
      std::process::exit(1);
    }
  }
}
