use std::sync::atomic::{AtomicU8, Ordering};

#[derive(
  Clone,
  Copy,
  Debug,
  Default,
  PartialEq,
  Eq,
  serde::Deserialize,
  serde::Serialize,
  schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Language {
  #[default]
  En,
  Ko,
}

impl Language {
  pub fn from_str_lossy(raw: &str) -> Option<Self> {
    let normalized = raw.trim().to_ascii_lowercase();
    match normalized.as_str() {
      "en" | "en-us" | "en-gb" | "english" | "영어" => Some(Self::En),
      "ko" | "ko-kr" | "kr" | "korean" | "한국어" | "한글" => Some(Self::Ko),
      _ => None,
    }
  }

  pub fn as_str(self) -> &'static str {
    match self {
      Self::En => "en",
      Self::Ko => "ko",
    }
  }

  pub fn pick<'a>(self, en: &'a str, ko: &'a str) -> &'a str {
    match self {
      Self::En => en,
      Self::Ko => ko,
    }
  }

  pub fn is_ko(self) -> bool {
    matches!(self, Self::Ko)
  }
}

static CLI_LANG: AtomicU8 = AtomicU8::new(0);

pub fn cli_language() -> Language {
  match CLI_LANG.load(Ordering::Relaxed) {
    1 => Language::Ko,
    _ => Language::En,
  }
}

pub fn set_cli_language(lang: Language) {
  let code = match lang {
    Language::En => 0,
    Language::Ko => 1,
  };
  CLI_LANG.store(code, Ordering::Relaxed);
}

pub fn init_cli_language_from_env() {
  if let Ok(val) = std::env::var("VITAL_MARGIN_LANG")
    && let Some(lang) = Language::from_str_lossy(&val)
  {
    set_cli_language(lang);
  }
}

pub fn t<'a>(en: &'a str, ko: &'a str) -> &'a str {
  cli_language().pick(en, ko)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_language_aliases() {
    assert_eq!(Language::from_str_lossy("en"), Some(Language::En));
    assert_eq!(Language::from_str_lossy("English"), Some(Language::En));
    assert_eq!(Language::from_str_lossy("ko"), Some(Language::Ko));
    assert_eq!(Language::from_str_lossy("ko-KR"), Some(Language::Ko));
    assert_eq!(Language::from_str_lossy("한국어"), Some(Language::Ko));
    assert_eq!(Language::from_str_lossy("fr"), None);
  }
}
