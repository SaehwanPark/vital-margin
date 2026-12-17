use crate::i18n::t;

use super::competitive_parse::competitive_command_help_lines;
use super::display::{PromptContext, print_block, style};

pub fn print_context_help_with_topic(context: PromptContext, topic: Option<&str>) {
  print_block(&context_help_lines_with_topic(context, topic));
}

pub fn context_help_lines_with_topic(context: PromptContext, topic: Option<&str>) -> Vec<String> {
  if let Some(topic_name) = topic {
    if context == PromptContext::CompetitiveCommand {
      if let Some(help_lines) = command_topic_help_lines(topic_name) {
        return help_lines;
      } else {
        return vec![
          style::section_heading(
            style::EMOJI_BRIEFING,
            t(
              &format!("Help: unknown topic '{topic_name}'"),
              &format!("도움말: 알 수 없는 주제 '{topic_name}'"),
            ),
          ),
          style::warning(t(
            &format!(
              "  No specific help available for '{topic_name}'. Available commands: hold, invest, recruit, monitor, negotiate, commit, project."
            ),
            &format!(
              "  '{topic_name}'에 대한 세부 도움말이 없습니다. 사용 가능한 명령: hold, invest, recruit, monitor, negotiate, commit, project."
            ),
          )),
        ];
      }
    } else {
      return vec![
        style::section_heading(
          style::EMOJI_BRIEFING,
          t(
            &format!("Help: topic '{topic_name}'"),
            &format!("도움말: 주제 '{topic_name}'"),
          ),
        ),
        style::warning(t(
          "  Command-specific help is only available during the competitive campaign.",
          "  명령어별 세부 도움말은 경쟁 캠페인 진행 중에만 사용할 수 있습니다.",
        )),
        style::dim(t(
          "  For general menu help, type ? or help without any topic.",
          "  일반 메뉴 도움말을 보려면 주제 없이 ? 또는 help를 입력하세요.",
        )),
      ];
    }
  }
  context_help_lines(context)
}

pub fn context_help_lines(context: PromptContext) -> Vec<String> {
  let mut lines = vec![style::section_heading(
    style::EMOJI_BRIEFING,
    t("Help", "도움말"),
  )];

  match context {
    PromptContext::ResumeChoice => {
      lines.push(
        t(
          "  Resume continues your saved interactive session.",
          "  이어하기(r)는 저장된 대화형 세션을 계속 진행합니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Start over deletes the autosave and begins a fresh run.",
          "  새로 시작(n)은 자동 저장을 삭제하고 새 게임을 시작합니다.",
        )
        .to_string(),
      );
    }
    PromptContext::Campaign => {
      lines.push(
        t(
          "  Stabilization (Enter or 1): the playable five-turn regional demo.",
          "  안정화 튜토리얼 (Enter 또는 1): 5턴으로 구성된 지역 안정화 플레이 가능 데모입니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Competitive (2 or c): 24-month regional competitive market campaign.",
          "  경쟁 지역 시장 (2 또는 c): 24개월 경쟁 지역 시장 캠페인입니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Regional affiliation (3 or a): six-stage nonprofit partner decision scenario.",
          "  지역 제휴 (3 또는 a): 6단계 비영리 파트너 제휴 의사결정 시나리오입니다.",
        )
        .to_string(),
      );
    }
    PromptContext::Difficulty => {
      lines.push(
        t(
          "  Difficulty sets rival count (K) and monthly action-point budgets.",
          "  난이도는 AI 경쟁자 수(K)와 월간 행동력(AP) 예산을 결정합니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Normal (Enter or 2) is the default competitive tier.",
          "  보통 (Enter 또는 2)이 기본 경쟁 난이도입니다.",
        )
        .to_string(),
      );
    }
    PromptContext::PlayMode => {
      lines.push(
        t(
          "  Interactive (Enter or i): choose each turn yourself.",
          "  대화형 (Enter 또는 i): 매 턴 직접 수치를 입력합니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Beginner (b): multiple-choice turns with pros, cons, and trade-offs.",
          "  초보자 (b): 장단점과 상충관계가 안내되는 객관식 턴입니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Presets 1–3: watch a scripted five-turn strategy path.",
          "  프리셋 1–3: 미리 구성된 5턴 전략 경로를 실행합니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Read the executive dashboard above for starting cash, capacity, and trust.",
          "  위의 경영 대시보드에서 초기 현금, 병상 역량, 신뢰도를 확인하세요.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Reported access and quality may differ from true conditions during play.",
          "  플레이 중 보고된 접근성과 질 지표는 실제 상태와 다를 수 있습니다.",
        )
        .to_string(),
      );
    }
    PromptContext::Seed => {
      lines.push(
        t(
          "  The seed fixes stochastic inputs and ties together reproducible classroom runs.",
          "  시드는 확률적 입력을 고정하여 재현 가능한 실행 결과를 만듭니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  The same seed and choices always produce the same outcome for a given campaign.",
          "  동일한 캠페인에서 같은 시드와 선택을 사용하면 항상 같은 결과가 나옵니다.",
        )
        .to_string(),
      );
    }
    PromptContext::TurnCommand { turn } => {
      lines.extend(turn_help_lines(turn));
      lines.push(
        t(
          "  Press Enter without typing to accept the listed defaults.",
          "  아무것도 입력하지 않고 Enter를 누르면 표시된 기본값이 적용됩니다.",
        )
        .to_string(),
      );
    }
    PromptContext::BeginnerTurn { turn } => {
      lines.push(
        t(
          &format!("  Turn {turn}: pick 1, 2, or 3 to choose a curated option."),
          &format!("  {turn}턴: 1, 2, 3 중 하나를 골라 선택하세요."),
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Options mirror the three preset strategy paths for this decision.",
          "  각 선택지는 이번 의사결정에 대한 세 가지 전략 경로를 반영합니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Recommendability is guidance only — outcomes still depend on rivals and payers.",
          "  권장 여부는 참고용일 뿐이며, 실제 결과는 경쟁자와 보험자 반응에 따라 달라집니다.",
        )
        .to_string(),
      );
    }
    PromptContext::ReplayExport => {
      lines.push(
        t(
          "  Replay artifacts record the full run for classroom analysis.",
          "  리플레이 아티팩트는 사후 분석을 위해 전체 실행 기록을 저장합니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Press Enter to skip export.",
          "  내보내기를 건너뛰려면 Enter를 누르세요.",
        )
        .to_string(),
      );
    }
    PromptContext::ValidationDemo => {
      lines.push(
        t(
          "  Preset batches exercise AP, cash, and political capital validation.",
          "  프리셋 배치는 행동력(AP), 현금, 정치자본(PC) 검증을 시연합니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Demo 4 uses constrained political capital (2) to show PC failure.",
          "  데모 4는 제한된 정치자본(2)을 사용하여 PC 부족 실패 사례를 보여줍니다.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Press Enter to skip the validation demo.",
          "  검증 데모를 건너뛰려면 Enter를 누르세요.",
        )
        .to_string(),
      );
    }
    PromptContext::CompetitiveCommand => {
      lines.push(
        t(
          "  Enter one or more competitive commands using verb arg=value syntax.",
          "  verb arg=value 형식으로 하나 이상의 경쟁 명령을 입력하세요.",
        )
        .to_string(),
      );
      lines.push(
        t(
          "  Separate multiple commands with semicolons on one line.",
          "  한 줄에 여러 명령을 입력할 때는 세미콜론(;)으로 구분하세요.",
        )
        .to_string(),
      );
      lines.push(t("  Available commands:", "  사용 가능한 명령:").to_string());
      for command_line in competitive_command_help_lines() {
        lines.push(format!(
          "    {}",
          format_competitive_help_line(&command_line)
        ));
      }
      // Note: Keep command details here aligned with `command_topic_help_lines` below to avoid doc drift.
      lines.push(
        t(
          "  Command descriptions and resource costs:",
          "  명령 설명 및 자원 비용:",
        )
        .to_string(),
      );
      lines.push(
        t(
          "    hold: Do nothing. Costs 0 AP, $0 cash, 0 PC.",
          "    hold: 아무 행동도 하지 않습니다. 비용: 0 AP, 현금 $0, 0 PC.",
        )
        .to_string(),
      );
      lines.push(t(
        "    invest domain=beds|outpatient|technology|emergency|icu|obstetrics|psychiatric|cardiology|oncology|infusion|neurology|asc amount=<int>: Expand capacity. Costs 1 AP, cash amount. Beds, outpatient services, technology, emergency, ICU, obstetrics, psychiatric, cardiology, oncology, infusion, neurology, or ASC investments.",
        "    invest domain=beds|outpatient|technology|emergency|icu|obstetrics|psychiatric|cardiology|oncology|infusion|neurology|asc amount=<int>: 역량을 확장합니다. 비용: 1 AP, 입력 금액만큼 현금.",
      ).to_string());
      lines.push(t(
        "    recruit role=nurse|physician|admin headcount=<int>: Hire personnel. Costs 1 AP, $5 cash per headcount. Delays: nurse (1 mo), admin (2 mo), physician (3 mo). Can lower trust.",
        "    recruit role=nurse|physician|admin headcount=<int>: 인력을 채용합니다. 비용: 1 AP, 인원당 현금 $5. 배치 지연: 간호사(1개월), 행정(2개월), 의사(3개월). 대규모 채용 시 신뢰도가 하락할 수 있습니다.",
      ).to_string());
      lines.push(t(
        "    monitor target=northlake|summit|valley|metro depth=<1-3>: View competitor activity. Costs AP equal to depth, $0 cash, 0 PC.",
        "    monitor target=northlake|summit|valley|metro depth=<1-3>: 경쟁자 활동을 조사합니다. 비용: depth와 동일한 AP, 현금 $0, 0 PC.",
      ).to_string());
      lines.push(t(
        "    negotiate payer=carrier_a|carrier_b|medicaid|medicare rate_posture=aggressive|neutral|conservative: Set payer commercial bid or align public compliance. Commercial: 1 AP, $0 cash, 2 PC. Medicaid: 1 AP, $5 cash, 2 PC (neutral posture only). Medicare: 1 AP, $10 cash, 2 PC (neutral posture only).",
        "    negotiate payer=carrier_a|carrier_b|medicaid|medicare rate_posture=aggressive|neutral|conservative: 민간 보험자 수가 협상 또는 공공 보험 준수 태세 설정. 민간: 1 AP, $0, 2 PC / Medicaid: 1 AP, $5, 2 PC (neutral만 가능) / Medicare: 1 AP, $10, 2 PC (neutral만 가능).",
      ).to_string());
      lines.push(t(
        "    commit pledge_type=access|quality|workforce level=<1-5>: Public legitimacy commitments. Costs 1 AP, $0 cash, 1 PC. Access pledges can reduce scrutiny, but repeated pledges do not replace durable capacity, staffing, monitoring, or payer work.",
        "    commit pledge_type=access|quality|workforce level=<1-5>: 대외 정당성 공약. 비용: 1 AP, 현금 $0, 1 PC. 접근성 공약은 규제 압박을 줄일 수 있으나, 지속적 역량·인력·협상을 대체하지는 못합니다.",
      ).to_string());
      lines.push(t(
        "    project kind=ehr_epic|ehr_cerner|tower|clinic_network|emergency_pavilion|icu_wing|obstetrics_unit|psychiatric_unit|cardiology_unit|oncology_unit|infusion_center|neurology_unit|asc_unit budget=<int>: Multi-month capital projects. Costs 2 AP (3 AP for icu_wing or oncology_unit), monthly cash draw (budget/duration). Duration: epic/cerner (12 mo), tower (12 mo), clinic_network (9 mo), emergency_pavilion (6 mo), icu_wing (12 mo), obstetrics_unit (9 mo), psychiatric_unit (6 mo), cardiology_unit (6 mo), oncology_unit (9 mo), infusion_center (6 mo), neurology_unit (6 mo), asc_unit (6 mo). Max 2 concurrent projects.",
        "    project kind=ehr_epic|ehr_cerner|tower|clinic_network|emergency_pavilion|icu_wing|obstetrics_unit|psychiatric_unit|cardiology_unit|oncology_unit|infusion_center|neurology_unit|asc_unit budget=<int>: 다개월 자본 프로젝트. 비용: 2 AP (icu_wing, oncology_unit은 3 AP), 월별 현금 분할 지출(budget/기간). 동시 진행 최대 2건.",
      ).to_string());
      lines.push(
        t(
          "  Press Enter to use the fallback batch for this month.",
          "  이번 달 기본 배치를 사용하려면 Enter를 누르세요.",
        )
        .to_string(),
      );
    }
  }

  lines.push(style::dim(t(
    "  Type your choice again after reading help.",
    "  도움말을 읽은 후 선택지를 다시 입력하세요.",
  )));
  lines
}

fn format_competitive_help_line(line: &str) -> String {
  if line.starts_with("Separate ") {
    return style::dim(line);
  }

  if line.contains(char::is_whitespace) {
    let mut parts = line.splitn(2, char::is_whitespace);
    let verb = parts.next().unwrap_or_default();
    let rest = parts.next().unwrap_or("").trim();
    if rest.is_empty() {
      style::command_token(verb)
    } else {
      format!(
        "{} {}",
        style::command_token(verb),
        style::argument_token(rest)
      )
    }
  } else {
    style::command_token(line)
  }
}

fn turn_help_lines(turn: u32) -> Vec<String> {
  match turn {
    1 => vec![
      t(
        "  Turn 1 — capacity and payer posture: add staffed beds, spend capital, and bid a commercial rate.",
        "  1턴 — 병상 역량 및 보험자 태세: 가용 병상을 추가하고 자본을 지출하며 민간 수가를 제시합니다.",
      ).to_string(),
      t(
        "  Higher beds and spend improve access but consume cash; above-target rates need visible payer leverage from reported access, capacity, or quality context.",
        "  병상과 지출이 많을수록 접근성이 높아지지만 현금이 소모됩니다. 높은 수가를 요구하려면 보고된 접근성·역량·질 지표에서 가시적 협상력이 필요합니다.",
      ).to_string(),
    ],
    2 => vec![
      t(
        "  Turn 2 — state access mandate: advocacy spend and an access commitment signal responsiveness.",
        "  2턴 — 주정부 접근성 의무: 대외 옹호 지출과 접근성 약속으로 대응 의지를 보입니다.",
      ).to_string(),
      t(
        "  Balance policy pressure relief against cash and credibility.",
        "  정책 압박 완화와 현금·신뢰도 사이의 균형을 맞추세요.",
      ).to_string(),
    ],
    3 => vec![
      t(
        "  Turn 3 — workforce pressure: retention spend and schedule relief affect workforce trust.",
        "  3턴 — 인력 압박: 인력 유지 지출과 근무 일정 완화가 인력 신뢰에 영향을 미칩니다.",
      ).to_string(),
      t(
        "  Under-committing can erode labor cooperation.",
        "  약속이 부족하면 노사 협력이 약화될 수 있습니다.",
      ).to_string(),
    ],
    4 => vec![
      t(
        "  Turn 4 — regional access coalition: shared investment and access commitment.",
        "  4턴 — 지역 접근성 연합: 공동 투자와 접근성 약속을 결정합니다.",
      ).to_string(),
      t(
        "  Coalition leverage depends on credible participation.",
        "  연합 내 영향력은 신뢰할 수 있는 참여 수준에 달려 있습니다.",
      ).to_string(),
    ],
    5 => vec![
      t(
        "  Turn 5 — competitor capacity: defensive capital and access posture.",
        "  5턴 — 경쟁자 병상 확장 대응: 방어적 자본 투자와 접근성 태세를 정합니다.",
      ).to_string(),
      t(
        "  Read the market competition briefing before choosing.",
        "  선택하기 전에 시장 경쟁 브리핑을 확인하세요.",
      ).to_string(),
    ],
    _ => vec![t(
      "  Enter integers as shown in the field list.",
      "  항목 목록에 표시된 대로 정수를 입력하세요.",
    ).to_string()],
  }
}

pub fn new_player_cue_lines() -> Vec<String> {
  vec![
    style::section_heading(style::EMOJI_BRIEFING, t("New player", "신규 플레이어 안내")),
    t(
      "  Suggested flow each turn: uncertainty preview → executive briefing → your decision.",
      "  매 턴 권장 흐름: 불확실성 미리보기 → 경영 브리핑 → 의사결정.",
    ).to_string(),
    t(
      "  Type ? or help anytime for context; q, quit, or exit saves and leaves (interactive only).",
      "  언제든 ? 또는 help로 도움말을 볼 수 있으며, q/quit/exit로 저장 후 종료할 수 있습니다 (대화형 전용).",
    ).to_string(),
    style::dim(t(
      "  This note is shown once; use ? later for help.",
      "  이 안내는 한 번만 표시됩니다. 이후에는 ?를 입력하세요.",
    )).to_string(),
  ]
}

pub fn turn_hint(turn: u32) -> Option<&'static str> {
  match turn {
    1 => Some(t(
      "Tip: compare capital spend, added beds, and rate posture; payers respond to visible leverage, not rate asks alone.",
      "팁: 자본 지출, 추가 병상, 수가 태세를 함께 비교하세요. 보험자는 요구치만이 아니라 가시적 협상력에 반응합니다.",
    )),
    2 => Some(t(
      "Tip: advocacy spend is capped — pair it with a credible access commitment.",
      "팁: 대외 옹호 지출에는 상한이 있으므로 신뢰할 수 있는 접근성 약속과 함께 제시하세요.",
    )),
    3 => Some(t(
      "Tip: schedule relief must be at least 1; balance spend and commitment.",
      "팁: 근무 일정 완화는 최소 1 이상이어야 합니다. 지출과 약속의 균형을 맞추세요.",
    )),
    4 => Some(t(
      "Tip: coalition investment and shared access move together.",
      "팁: 연합 투자와 공동 접근성 약속은 함께 움직입니다.",
    )),
    5 => Some(t(
      "Tip: defensive capital competes with cash reserves for access posture.",
      "팁: 방어적 자본 투자는 접근성 태세 유지를 위해 현금 유보금과 경쟁합니다.",
    )),
    _ => None,
  }
}

// Note: Keep command details here aligned with `PromptContext::CompetitiveCommand` help block above to avoid doc drift.
fn command_topic_help_lines(verb: &str) -> Option<Vec<String>> {
  let verb_lower = verb.trim().to_ascii_lowercase();
  match verb_lower.as_str() {
    "hold" => Some(vec![
      style::section_heading(style::EMOJI_BRIEFING, "Help: hold"),
      style::label_value("  Usage", &style::accent("hold")),
      style::label_value("  Description", "Do nothing for the current month."),
      style::label_value("  Resource Costs", "Costs 0 AP, $0 cash, 0 PC."),
      style::label_value(
        "  Strategic Guidance",
        "Use hold to pass the turn when cash is strained and you need to wait, or to observe rival activity without committing resources.",
      ),
    ]),
    "invest" => Some(vec![
      style::section_heading(style::EMOJI_BRIEFING, "Help: invest"),
      style::label_value(
        "  Usage",
        &format!(
          "{} {}",
          style::accent("invest"),
          style::dim(
            "domain=beds|outpatient|technology|emergency|icu|obstetrics|psychiatric|cardiology|oncology|infusion|neurology|asc amount=<int>"
          )
        ),
      ),
      style::label_value("  Description", "Expand local service capacities."),
      style::label_value(
        "  Resource Costs",
        "Costs 1 AP, cash equal to the amount invested.",
      ),
      style::label_value("  Domains", ""),
      style::dim("    - beds: Expands staffed inpatient bed capacity."),
      style::dim("    - outpatient: Expands outpatient clinic services."),
      style::dim("    - technology: Upgrades system technology infrastructure."),
      style::dim("    - emergency: Expands emergency department bays."),
      style::dim("    - icu: Expands intensive care unit beds."),
      style::dim("    - obstetrics: Expands obstetrics beds."),
      style::dim("    - psychiatric: Expands psychiatric beds."),
      style::dim("    - cardiology: Expands cardiology beds."),
      style::dim("    - oncology: Expands oncology beds."),
      style::dim("    - infusion: Expands outpatient infusion bays."),
      style::dim("    - neurology: Expands neurology beds."),
      style::dim("    - asc: Expands outpatient ASC bays."),
      style::label_value(
        "  Strategic Guidance",
        "Building capacity increases access and quality potential but consumes cash. Keep an eye on your cash runway before investing large amounts.",
      ),
    ]),
    "recruit" => Some(vec![
      style::section_heading(style::EMOJI_BRIEFING, "Help: recruit"),
      style::label_value(
        "  Usage",
        &format!(
          "{} {}",
          style::accent("recruit"),
          style::dim("role=nurse|physician|admin headcount=<int>")
        ),
      ),
      style::label_value("  Description", "Hire and onboard healthcare personnel."),
      style::label_value(
        "  Resource Costs",
        "Costs 1 AP, $5 cash per headcount, 0 PC.",
      ),
      style::label_value("  Onboarding Delays", ""),
      style::dim("    - nurse: 1 month delay (available next month)"),
      style::dim("    - admin: 2 months delay (available in 2 months)"),
      style::dim("    - physician: 3 months delay (available in 3 months)"),
      style::label_value(
        "  Strategic Guidance",
        "Hiring staff resolves capacity bottlenecks, but recruitment takes time. Sudden high-volume recruitment can strain short-term workforce trust.",
      ),
    ]),
    "monitor" => Some(vec![
      style::section_heading(style::EMOJI_BRIEFING, "Help: monitor"),
      style::label_value(
        "  Usage",
        &format!(
          "{} {}",
          style::accent("monitor"),
          style::dim("target=northlake|summit|valley|metro depth=<1-3>")
        ),
      ),
      style::label_value(
        "  Description",
        "Audit and spy on rival health system capacity and strategic moves.",
      ),
      style::label_value(
        "  Resource Costs",
        "Costs Action Points (AP) equal to depth, $0 cash, 0 PC.",
      ),
      style::label_value("  Depths", ""),
      style::dim("    - depth=1: Basic visibility into public actions and announcements."),
      style::dim("    - depth=2: Deeper capacity metrics and private project information."),
      style::dim("    - depth=3: Full strategic target detail and rationale observation."),
      style::label_value(
        "  Strategic Guidance",
        "Information is power; monitor rivals before making major market plays. Monitor costs AP but no cash, making it a great low-burn choice.",
      ),
    ]),
    "negotiate" => Some(vec![
      style::section_heading(style::EMOJI_BRIEFING, "Help: negotiate"),
      style::label_value(
        "  Usage",
        &format!(
          "{} {}",
          style::accent("negotiate"),
          style::dim(
            "payer=carrier_a|carrier_b|medicaid|medicare rate_posture=aggressive|neutral|conservative"
          )
        ),
      ),
      style::label_value(
        "  Description",
        "Renegotiate commercial payment rates with insurance carriers, or align public Medicaid/Medicare compliance.",
      ),
      style::label_value(
        "  Resource Costs",
        "Commercial (carrier_a/carrier_b): 1 AP, $0 cash, 2 PC.\n  Medicaid: 1 AP, $5 cash, 2 PC (neutral posture only).\n  Medicare: 1 AP, $10 cash, 2 PC (neutral posture only).",
      ),
      style::label_value("  Postures", ""),
      style::dim(
        "    - aggressive: Demand maximum rates (Commercial only). High revenue potential but risks contract renewal failure if you lack leverage.",
      ),
      style::dim(
        "    - neutral: Propose balanced rate increases (Commercial), or align Medicaid/Medicare compliance.",
      ),
      style::dim(
        "    - conservative: Offer concessions for a guaranteed renewal (Commercial only).",
      ),
      style::label_value(
        "  Strategic Guidance",
        "Commercial negotiations require leverage to succeed. Medicaid compliance alignment represents lobbying/compliance and does not increase market share; instead, it directly improves access index (+3) and reduces policy pressure (-3). Medicare compliance alignment represents quality reporting compliance and directly improves quality index (+3) and reduces policy pressure (-3).",
      ),
    ]),
    "commit" => Some(vec![
      style::section_heading(style::EMOJI_BRIEFING, "Help: commit"),
      style::label_value(
        "  Usage",
        &format!(
          "{} {}",
          style::accent("commit"),
          style::dim("pledge_type=access|quality|workforce level=<1-5>")
        ),
      ),
      style::label_value(
        "  Description",
        "Make public commitments to build trust and legitimacy with officials or resolve workforce disputes.",
      ),
      style::label_value("  Resource Costs", "Costs 1 AP, $0 cash, 1 PC."),
      style::label_value("  Pledges", ""),
      style::dim("    - access: Pledges to improve or protect healthcare access."),
      style::dim("    - quality: Pledges to enhance care quality indices."),
      style::dim("    - workforce: Pledges to accept RNA wage demands during workforce disputes."),
      style::label_value(
        "  Strategic Guidance",
        "Public commitments build political goodwill and long-term trust. Use access pledges when scrutiny is high, but do not repeat them as a substitute for durable capacity, staffing, monitoring, or payer work. Failing to meet your commitments will severely damage system credibility.",
      ),
    ]),
    "project" => Some(vec![
      style::section_heading(style::EMOJI_BRIEFING, "Help: project"),
      style::label_value(
        "  Usage",
        &format!(
          "{} {}",
          style::accent("project"),
          style::dim(
            "kind=ehr_epic|ehr_cerner|tower|clinic_network|emergency_pavilion|icu_wing|obstetrics_unit|psychiatric_unit|cardiology_unit|oncology_unit|infusion_center|neurology_unit|asc_unit budget=<int>"
          )
        ),
      ),
      style::label_value(
        "  Description",
        "Launch major multi-month infrastructure and capital projects.",
      ),
      style::label_value(
        "  Resource Costs",
        "Costs 2 AP (3 AP for icu_wing or oncology_unit), monthly cash draw equal to budget divided by duration.",
      ),
      style::label_value("  Project Kinds & Durations", ""),
      style::dim("    - ehr_epic: EHR implementation. Duration 12 months."),
      style::dim("    - ehr_cerner: EHR implementation. Duration 12 months."),
      style::dim("    - tower: Facility tower construction. Duration 12 months."),
      style::dim("    - clinic_network: Clinic network expansion. Duration 9 months."),
      style::dim(
        "    - emergency_pavilion: Emergency department pavilion expansion. Duration 6 months.",
      ),
      style::dim("    - icu_wing: Intensive Care Unit wing expansion. Duration 12 months."),
      style::dim(
        "    - obstetrics_unit: Labor & Delivery Obstetrics unit expansion. Duration 9 months.",
      ),
      style::dim(
        "    - psychiatric_unit: Inpatient Psychiatric Unit expansion. Duration 6 months.",
      ),
      style::dim("    - cardiology_unit: Inpatient Cardiology Unit expansion. Duration 6 months."),
      style::dim("    - oncology_unit: Inpatient Oncology Unit expansion. Duration 9 months."),
      style::dim("    - infusion_center: Outpatient Infusion Center expansion. Duration 6 months."),
      style::dim("    - neurology_unit: Inpatient Neurology Unit expansion. Duration 6 months."),
      style::dim(
        "    - asc_unit: Outpatient Ambulatory Surgery Center expansion. Duration 6 months.",
      ),
      style::label_value(
        "  Constraints",
        "Maximum of 2 concurrent projects allowed at any time.",
      ),
      style::label_value(
        "  Strategic Guidance",
        "Projects provide powerful long-term benefits but tie up monthly cash flow. Make sure your cash reserves can support the monthly draws over the duration.",
      ),
    ]),
    _ => None,
  }
}

#[cfg(test)]
fn guidance_has_no_outcome_spoilers(text: &str) -> bool {
  let lower = text.to_ascii_lowercase();
  ![
    "reject",
    "counter",
    "grant flexibility",
    "work action",
    "full partnership",
    "accelerate",
    "partialretreat",
    "state hash",
  ]
  .iter()
  .any(|token| lower.contains(token))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn help_text_avoids_actor_outcome_spoilers() {
    for context in [
      PromptContext::ResumeChoice,
      PromptContext::PlayMode,
      PromptContext::Seed,
      PromptContext::TurnCommand { turn: 1 },
      PromptContext::BeginnerTurn { turn: 2 },
      PromptContext::ReplayExport,
      PromptContext::CompetitiveCommand,
    ] {
      let text = context_help_lines(context).join("\n");
      assert!(
        guidance_has_no_outcome_spoilers(&text),
        "help for {context:?} leaked spoilers"
      );
    }
  }

  #[test]
  fn turn_hints_avoid_actor_outcome_spoilers() {
    for turn in 1..=5 {
      if let Some(hint) = turn_hint(turn) {
        assert!(guidance_has_no_outcome_spoilers(hint));
      }
    }
  }

  #[test]
  fn competitive_help_lists_available_commands() {
    let text = context_help_lines(PromptContext::CompetitiveCommand).join("\n");
    assert!(text.contains("Available commands"));
    assert!(text.contains("invest"));
    assert!(text.contains("recruit"));
  }

  #[test]
  fn payer_help_mentions_leverage_without_spoilers() {
    let text = context_help_lines(PromptContext::TurnCommand { turn: 1 }).join("\n");

    assert!(text.contains("above-target rates"));
    assert!(text.contains("visible payer leverage"));
    assert!(guidance_has_no_outcome_spoilers(&text));
  }

  #[test]
  fn commit_help_distinguishes_access_pledges_from_durable_actions() {
    let lines = command_topic_help_lines("commit").expect("commit help");
    let joined = lines.join("\n");

    assert!(joined.contains("Use access pledges when scrutiny is high"));
    assert!(joined.contains("durable capacity, staffing, monitoring, or payer work"));
  }

  #[test]
  fn competitive_general_help_matches_current_capacity_vocabularies() {
    let joined = context_help_lines(PromptContext::CompetitiveCommand).join("\n");

    for expected in [
      "neurology",
      "asc",
      "neurology_unit",
      "asc_unit",
      "repeated pledges do not replace durable capacity",
    ] {
      assert!(joined.contains(expected), "missing {expected}");
    }
  }

  #[test]
  fn test_topic_help_for_valid_verbs() {
    for verb in [
      "hold",
      "invest",
      "recruit",
      "monitor",
      "negotiate",
      "commit",
      "project",
    ] {
      let help = context_help_lines_with_topic(PromptContext::CompetitiveCommand, Some(verb));
      let text = help.join("\n");
      assert!(text.contains("Help:"));
      assert!(text.contains("Usage"));
      assert!(text.contains("Description"));
      assert!(guidance_has_no_outcome_spoilers(&text));
    }
  }

  #[test]
  fn test_topic_help_for_invalid_verb() {
    let help =
      context_help_lines_with_topic(PromptContext::CompetitiveCommand, Some("invalid_verb"));
    let text = help.join("\n");
    assert!(text.contains("Help: unknown topic"));
    assert!(text.contains("No specific help available"));
  }

  #[test]
  fn test_topic_help_for_non_competitive_context() {
    let help = context_help_lines_with_topic(PromptContext::Campaign, Some("recruit"));
    let text = help.join("\n");
    assert!(text.contains("Help: topic 'recruit'"));
    assert!(text.contains("Command-specific help is only available"));
  }
}
