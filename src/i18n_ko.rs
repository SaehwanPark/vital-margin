use serde_json::Value;

const SKIP_JSON_KEYS: &[&str] = &[
  "schema_version",
  "session_id",
  "campaign",
  "id",
  "status",
  "target_id",
  "command_template",
  "canonical_command",
  "canonical_command_text",
  "state_hash",
  "input_type",
  "options",
  "icon",
  "visualization_kind",
  "source",
  "url",
  "license",
  "sha256",
  "code",
  "storage",
  "command_hint",
  "action_id",
  "domain",
  "kind",
  "target",
  "payer",
  "rate_posture",
  "pledge_type",
  "role",
  "difficulty",
];

pub fn localize_json_ko(value: &mut Value) {
  localize_json_inner(value, None);
}

fn localize_json_inner(value: &mut Value, current_key: Option<&str>) {
  match value {
    Value::String(s) => {
      if let Some(key) = current_key
        && SKIP_JSON_KEYS.contains(&key)
      {
        return;
      }
      // Keep machine-like parameter names inside `parameters` arrays untouched.
      if current_key == Some("name") && s.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
        return;
      }
      let translated = translate_ko(s);
      if translated != *s {
        *s = translated;
      }
    }
    Value::Array(items) => {
      for item in items {
        localize_json_inner(item, current_key);
      }
    }
    Value::Object(map) => {
      for (key, val) in map.iter_mut() {
        localize_json_inner(val, Some(key.as_str()));
      }
    }
    _ => {}
  }
}

pub fn translate_ko(text: &str) -> String {
  if let Some(exact) = exact_ko(text) {
    return exact.to_string();
  }
  if let Some(patterned) = pattern_ko(text) {
    return patterned;
  }
  text.to_string()
}

fn exact_ko(text: &str) -> Option<&'static str> {
  Some(match text {
    // Months
    "January" => "1월",
    "February" => "2월",
    "March" => "3월",
    "April" => "4월",
    "May" => "5월",
    "June" => "6월",
    "July" => "7월",
    "August" => "8월",
    "September" => "9월",
    "October" => "10월",
    "November" => "11월",
    "December" => "12월",

    // Status labels & runway
    "Watch" => "주의",
    "Stable" => "안정",
    "Improving" => "개선 중",
    "Uncertain" => "불확실",
    "Constrained" => "제약됨",
    "Delayed" => "지연됨",
    "Critical" => "위험",
    "Revised" => "수정됨",
    "Reported" => "보고됨",
    "Public signal only" => "공개 신호만 표시",
    "Unavailable" => "미공개",
    "COMFORTABLE" | "Comfortable" => "여유",
    "WATCH" => "주의",
    "STRAINED" | "Strained" => "긴축",
    "none" => "없음",

    // Common institution / facility / metric labels
    "Riverside Community Health" => "리버사이드 지역사회 의료원",
    "Northlake Health" => "노스레이크 헬스",
    "Summit Care" => "서밋 케어",
    "Valley Memorial" => "밸리 메모리얼",
    "Metro Health" => "메트로 헬스",
    "Player system" => "플레이어 의료 시스템",
    "Public rival" => "공개 경쟁 기관",
    "Nonprofit partner" => "비영리 파트너",
    "Cash" => "현금",
    "Action points" => "행동력(AP)",
    "Political capital" => "정치자본(PC)",
    "Access index" => "접근성 지수",
    "Quality index" => "질 지수",
    "Access" => "접근성",
    "Quality" => "질 지표",
    "Workforce trust" => "인력 신뢰",
    "Community trust" => "지역사회 신뢰",
    "Nurses" => "간호사",
    "Physicians" => "의사",
    "Admins" => "행정 인력",
    "Staffed beds" => "가용 병상",
    "Outpatient capacity" => "외래 역량",
    "Technology" => "기술 인프라",
    "Emergency capacity" => "응급실 역량",
    "ICU capacity" => "중환자실(ICU) 역량",
    "Obstetrics capacity" => "산부인과 역량",
    "Psychiatric capacity" => "정신건강의학과 역량",
    "Cardiology capacity" => "심장내과 역량",
    "Oncology capacity" => "종양내과 역량",
    "Infusion capacity" => "주사치료센터 역량",
    "Neurology capacity" => "신경과 역량",
    "ASC capacity" => "외래수술센터(ASC) 역량",
    "Demand" => "수요",
    "Treated volume" => "진료량",
    "Unmet demand" => "미충족 수요",
    "Revenue" => "수익",
    "Operating cost" => "운영비",
    "Margin" => "영업수지",
    "Monthly margin" => "월간 수지",
    "Market share" => "시장 점유율",
    "Cash runway" => "현금 여력",
    "In-flight projects" => "진행 중 프로젝트",

    // Action catalog (competitive)
    "Hold" => "대기 (Hold)",
    "Current month proceeds without a new player action" => {
      "새 플레이어 행동 없이 이번 달을 진행합니다"
    }
    "Operating result remains host-resolved" => "운영 결과는 호스트가 처리합니다",
    "No additional action-point, cash, or political-capital cost" => {
      "추가 행동력(AP), 현금, 정치자본(PC) 비용이 없습니다"
    }
    "Invest in capacity" => "역량 투자 (Invest)",
    "Capacity domain" => "역량 분야",
    "Cash amount" => "투자 금액",
    "Spend is committed now; capacity result is host-resolved" => {
      "지출은 즉시 확정되며 역량 변화는 호스트가 처리합니다"
    }
    "Operating and capacity result remains stochastic" => {
      "운영 및 역량 결과에는 확률적 불확실성이 남습니다"
    }
    "Host validates amount, domain, and available resources" => {
      "호스트가 금액, 분야, 보유 자원을 검증합니다"
    }
    "Recruit staff" => "인력 채용 (Recruit)",
    "Role" => "직군",
    "Headcount" => "채용 인원",
    "Role-specific staffing delay is host-reported" => {
      "직군별 배치 지연 기간은 호스트가 보고합니다"
    }
    "Candidate response and operating effect remain uncertain" => {
      "지원자 반응과 운영 효과는 불확실합니다"
    }
    "Host validates headcount and available resources" => {
      "호스트가 채용 인원과 보유 자원을 검증합니다"
    }
    "Monitor a rival" => "경쟁자 조사 (Monitor)",
    "Public rival target" => "공개 경쟁자 대상",
    "Observation depth" => "조사 깊이",
    "Information may arrive after the monitored interval" => {
      "정보는 조사 시점 이후 지연되어 도착할 수 있습니다"
    }
    "Private activity can remain unobserved" => "비공개 활동은 관측되지 않을 수 있습니다",
    "Host validates target, depth, and action points" => {
      "호스트가 대상, 깊이, 행동력(AP)을 검증합니다"
    }
    "Negotiate payer posture" => "보험자 협상 (Negotiate)",
    "Payer" => "보험자",
    "Rate posture" => "수가 태세",
    "Payer response is visible after host resolution" => "보험자 반응은 호스트 처리 후 표시됩니다",
    "Payer response and operating effect remain uncertain" => {
      "보험자 반응과 운영 효과는 불확실합니다"
    }
    "Host validates payer posture and political capital" => {
      "호스트가 협상 태세와 정치자본(PC)을 검증합니다"
    }
    "Make a public pledge" => "대외 공약 (Commit)",
    "Pledge type" => "공약 유형",
    "Commitment level" => "공약 수준",
    "Commitment is reviewed through later host observations" => {
      "공약 이행은 이후 호스트 관측을 통해 검토됩니다"
    }
    "Follow-through and institutional response remain uncertain" => {
      "이행 여부와 기관 반응은 불확실합니다"
    }
    "Host validates level and political capital" => "호스트가 수준과 정치자본(PC)을 검증합니다",
    "Start a capital or technology project" => "자본·기술 프로젝트 착수 (Project)",
    "Project kind" => "프로젝트 종류",
    "Project budget" => "프로젝트 예산",
    "Project-kind resolution delay is host-reported" => {
      "프로젝트 종류별 완공 지연 기간은 호스트가 보고합니다"
    }
    "Project timing and competitive effect remain uncertain" => {
      "프로젝트 일정과 경쟁 효과는 불확실합니다"
    }
    "Host validates budget, concurrency, AP, and cash" => {
      "호스트가 예산, 동시 진행 한도, AP, 현금을 검증합니다"
    }

    // Regional world / presentation
    "Player pending process" => "플레이어 진행 중 프로세스",
    "No in-flight player process is reported." => {
      "진행 중인 플레이어 프로세스가 보고되지 않았습니다."
    }
    "In-flight project" => "진행 중 프로젝트",
    "Private rival operations, facilities, resources, and projects are unavailable." => {
      "경쟁자의 비공개 운영, 시설, 자원, 프로젝트 정보는 제공되지 않습니다."
    }
    "Regional Board" => "지역 현황판",
    "Riverside" => "리버사이드",
    "Market" => "시장",
    "Policy" => "정책",

    // Resolution steps
    "Player action" => "플레이어 행동",
    "Institutional responses" => "기관 반응",
    "Committed effects" => "확정된 효과",
    "Updated observation" => "업데이트된 관측",

    // Observe bullets & briefings
    "state officials are increasing scrutiny of access and affordability" => {
      "주정부 당국이 의료 접근성과 비용 적정성에 대한 감시를 강화하고 있습니다"
    }
    "state policy attention is stable" => "주정부 정책 관심도는 안정적입니다",
    "a rival system is signaling outpatient capacity expansion nearby" => {
      "인근 경쟁 의료 시스템이 외래 역량 확장을 시사하고 있습니다"
    }
    "regional competitor capacity plans are being watched cautiously" => {
      "지역 경쟁자의 병상·역량 계획을 신중하게 주시하고 있습니다"
    }
    "Regional inpatient demand: stable-to-rising (+0.8% vs prior month, reported)" => {
      "지역 입원 수요: 안정세 내지 완만한 상승 (전월 대비 +0.8%, 보고 기준)"
    }
    "Commercial payer mix: two major carriers; renewal discussions expected Q4" => {
      "민간 보험자 구성: 주요 보험사 2곳; 4분기 계약 갱신 논의 예정"
    }
    "Summit capital budget allocation beyond marketing (unobserved)" => {
      "서밋 케어의 마케팅 외 자본 예산 배분 (미관측)"
    }
    "moderate; vacancy rate elevated in nursing" => "보통; 간호 인력 공석률 상승",
    "strained; vacancy rate elevated in nursing" => "긴장 상태; 간호 인력 공석률 상승",
    "State Medicaid director signal: access reporting scrutiny increasing" => {
      "주정부 Medicaid 국장 신호: 접근성 보고에 대한 감시가 강화되고 있습니다"
    }
    "Hospital association lobbying: workforce retention tax credit under committee review" => {
      "병원협회 로비 동향: 인력 유지 세액공제 법안이 위원회 심의 중입니다"
    }
    "Labor market note: recruit commands spend cash now, resolve after role-specific delays, and can strain workforce trust while capacity comes online" => {
      "노동시장 참고: 채용(recruit) 명령은 즉시 현금을 지출하고 직군별 지연 후 배치되며, 역량이 가동되는 동안 인력 신뢰에 부담을 줄 수 있습니다"
    }
    "No federal rule change this month" => "이번 달 연방 규정 변경 사항 없음",

    // Consultant notes
    "Cash-protective capacity: defer staffed-bed investment until runway improves" => {
      "현금 보호형 역량 전략: 현금 여력이 개선될 때까지 병상 투자를 유보"
    }
    "Defensive capacity: invest in staffed beds to protect access and share" => {
      "방어적 역량 전략: 접근성과 시장 점유율 보호를 위해 가용 병상에 투자"
    }
    "protects near-term runway but leaves capacity pressure unresolved" => {
      "단기 현금 여력을 보호하지만 역량 압박은 해소되지 않음"
    }
    "protects access and share but consumes cash before delayed capacity arrives" => {
      "접근성과 점유율을 보호하지만 지연된 역량이 도착하기 전에 현금을 소모함"
    }
    "Workforce-first: recruit nurses to address observed staffing strain" => {
      "인력 우선 전략: 관측된 인력 부족을 해소하기 위해 간호사 채용"
    }
    "Workforce resilience: recruit nurses before capacity constraints bind" => {
      "인력 회복력 전략: 역량 제약이 심화되기 전에 선제적으로 간호사 채용"
    }
    "spends cash and may lower workforce trust before delayed staffing relief arrives" => {
      "현금을 지출하며 지연된 인력 충원 효과가 나타나기 전에 인력 신뢰가 하락할 수 있음"
    }
    "Information-first: monitor an identified rival intelligence gap" => {
      "정보 우선 전략: 확인된 경쟁자 정보 공백을 조사(monitor)"
    }
    "Information-first: monitor rival activity before committing capital" => {
      "정보 우선 전략: 자본을 투입하기 전에 경쟁자 활동을 먼저 조사"
    }
    "costs AP and delays direct action; any signal remains partial" => {
      "AP를 소모하고 직접 행동을 늦추며, 수집되는 신호도 여전히 부분적임"
    }
    "Public legitimacy: make an access commitment to rebuild trust" => {
      "대외 정당성 전략: 신뢰 회복을 위해 접근성 공약 발표"
    }
    "Public access pledge: commit to an access target" => "공공 접근성 공약: 접근성 목표 약속",
    "may reduce policy pressure but creates a visible follow-through obligation" => {
      "정책 압박을 완화할 수 있으나 이행 여부에 대한 가시적 의무가 생김"
    }

    // Affiliation observe & transition
    "Remain independent: preserve cash and autonomy without affiliation effects" => {
      "독립 유지: 제휴 효과 없이 현금과 자율성을 보존합니다"
    }
    "Defer: preserve the option while accepting no immediate affiliation benefit" => {
      "보류: 즉각적인 제휴 이익은 없으나 선택권을 유지합니다"
    }
    "Pursue: spend resources for possible continuity and regional leverage" => {
      "추진: 진료 연속성과 지역 영향력 확보를 위해 자원을 투입합니다"
    }
    "Partner condition and institutional review are stylized game inputs, not legal forecasts." => {
      "파트너 상태와 기관 심사는 법률적 예측이 아닌 게임 내 양식화된 입력입니다."
    }
    "Community, labor, payer, and integration responses are outside Riverside authority." => {
      "지역사회, 노동조합, 보험자 및 통합 반응은 리버사이드의 권한 밖입니다."
    }
    "Riverside received a bounded partner condition report" => {
      "리버사이드가 제한된 파트너 상태 보고서를 수령했습니다"
    }
    "The partner met the fit and continuity threshold." => {
      "파트너가 적합성 및 연속성 기준을 충족했습니다."
    }
    "The partner's fit and continuity threshold." => {
      "파트너가 적합성 및 연속성 기준을 충족했습니다."
    }
    "The partner accepted the relationship with an explicit continuity condition." => {
      "파트너가 명시적인 진료 연속성 조건을 달아 제휴를 수락했습니다."
    }
    "The partner's fit and continuity concerns outweighed the package strength." => {
      "파트너의 적합성 및 연속성 우려가 제안 패키지의 강점보다 컸습니다."
    }
    "Riverside submitted the affiliation package for institutional review" => {
      "리버사이드가 제휴 패키지를 기관 심사에 제출했습니다"
    }
    "Review response is a stylized institutional outcome, not a legal prediction." => {
      "심사 결과는 법률적 예측이 아닌 양식화된 게임 내 기관 반응입니다."
    }
    "Labor response reflects workforce commitment and perceived disruption risk." => {
      "노동 반응은 인력 보호 공약과 인지된 변화 위험을 반영합니다."
    }
    "Payer response reflects continuity commitments and concentration concerns." => {
      "보험자 반응은 연속성 공약과 시장 집중 우려를 반영합니다."
    }
    "Community response reflects continuity and public-benefit commitments." => {
      "지역사회 반응은 연속성 및 공익 공약을 반영합니다."
    }
    "Riverside began early integration with initial drag and continuity effects" => {
      "리버사이드가 초기 통합 부담 및 연속성 효과와 함께 조기 통합을 시작했습니다"
    }
    "Riverside declined early integration after approval" => {
      "리버사이드가 승인 후 조기 통합을 거절했습니다"
    }
    "Riverside held its current affiliation posture" => {
      "리버사이드가 현재 제휴 태세를 유지했습니다"
    }

    // Debrief lines
    "Regional affiliation debrief (stylized educational scenario; not legal advice)" => {
      "지역 제휴 사후 분석 (교육용 양식화 시나리오이며 법률 자문이 아닙니다)"
    }
    "No committed transitions are available for debriefing." => {
      "사후 분석에 사용할 수 있는 확정된 전환 기록이 없습니다."
    }
    "Decision quality: review the observations recorded before each command; an unfavorable realization does not by itself make the decision poor." => {
      "의사결정 품질: 각 명령 이전에 기록된 관측치를 검토하세요. 불리한 결과 자체가 나쁜 의사결정을 의미하지는 않습니다."
    }
    "Actor utility and social welfare are separate: partner, review, labor, payer, and community responses are reported independently from Riverside metrics." => {
      "행위자 효용과 사회 후생은 분리되어 있습니다: 파트너, 심사, 노동조합, 보험자, 지역사회 반응은 리버사이드 지표와 독립적으로 보고됩니다."
    }
    "Alternatives for discussion: what would independence or deferral have preserved under the same reported information?" => {
      "토론 과제: 동일한 보고 정보 하에서 독립 유지 또는 보류를 선택했다면 무엇을 보존할 수 있었을까요?"
    }

    // GUI server errors
    "live GUI supports competitive-regional-v1, stabilization-v1, and regional-affiliation-v1 only" => {
      "라이브 GUI는 competitive-regional-v1, stabilization-v1, regional-affiliation-v1 캠페인만 지원합니다"
    }
    "Choose a supported launcher campaign or use cargo run for a custom scenario." => {
      "지원되는 캠페인을 선택하거나 사용자 지정 시나리오는 cargo run을 사용하세요."
    }
    "live GUI history currently supports competitive-regional-v1 only" => {
      "라이브 GUI 히스토리는 현재 competitive-regional-v1만 지원합니다"
    }
    "Use the campaign-specific host history interface." => {
      "캠페인별 호스트 히스토리 인터페이스를 사용하세요."
    }
    "Not found" => "찾을 수 없습니다",

    _ => return None,
  })
}

fn pattern_ko(text: &str) -> Option<String> {
  if let Some(rest) = text.strip_prefix("Rival ") {
    if let Some((name, detail)) = rest.split_once(" (observed, prior month): ") {
      return Some(format!(
        "경쟁자 {} (전월 관측): {}",
        translate_ko(name),
        translate_ko(detail)
      ));
    }
    if let Some((name, after)) = rest.split_once(" (monitor intel, month ")
      && let Some((month, detail)) = after.split_once("): ")
    {
      return Some(format!(
        "경쟁자 {} ({}개월차 조사 정보): {}",
        translate_ko(name),
        month,
        translate_ko(detail)
      ));
    }
  }

  if let Some(name) = text.strip_suffix(" private activity last month (not publicly disclosed)") {
    return Some(format!(
      "{}의 전월 비공개 활동 (대외 미공개)",
      translate_ko(name)
    ));
  }
  if let Some(name) = text.strip_suffix(" activity last month (no public signals)") {
    return Some(format!(
      "{}의 전월 활동 (공개 신호 없음)",
      translate_ko(name)
    ));
  }
  if let Some(name) = text.strip_suffix(" private detail") {
    return Some(format!("{} 비공개 세부 정보", translate_ko(name)));
  }
  if let Some(name) = text.strip_suffix(" public signal") {
    return Some(format!("{} 공개 신호", translate_ko(name)));
  }
  if let Some(rest) = text.strip_prefix("No public signal reported for observed month ") {
    let month = rest.trim_end_matches('.');
    return Some(format!(
      "{month}개월차 관측 기준 보고된 공개 신호가 없습니다."
    ));
  }
  if let Some(rest) = text.strip_prefix("Riverside chose the ")
    && let Some(posture) = rest.strip_suffix(" posture")
  {
    return Some(format!("리버사이드가 {posture} 태세를 선택했습니다"));
  }
  if let Some(rest) = text.strip_prefix("Riverside proposed ")
    && let Some(pts) = rest.strip_suffix(" commitment points")
  {
    return Some(format!("리버사이드가 총 {pts}점의 공약을 제안했습니다"));
  }
  if let Some(rest) = text.strip_prefix("Institutional review resolved as ") {
    return Some(format!("기관 심사 결과가 {rest}(으)로 확정되었습니다"));
  }
  if let Some(rest) = text.strip_prefix("Turn ")
    && let Some((num, suffix)) = rest.split_once(" — ")
  {
    return Some(format!("{num}턴 — {}", translate_ko(suffix)));
  }
  if let Some(rest) = text.strip_prefix("Month ")
    && let Some((num, suffix)) = rest.split_once(" — ")
  {
    return Some(format!("{num}개월차 — {}", translate_ko(suffix)));
  }

  // Project progress strings: e.g. "Tower (11 mos left, $5k/mo draw)"
  if let Some((proj, rest)) = text.split_once(" (")
    && let Some((mos, after_mos)) = rest.split_once(" mos left, ")
    && let Some(draw) = after_mos.strip_suffix("/mo draw)")
  {
    return Some(format!("{proj} (남은 기간 {mos}개월, 월 {draw} 지출)"));
  }

  // Debrief & resolution common prefixes
  if let Some(rest) = text.strip_prefix("Stages committed: ") {
    return Some(format!("확정된 단계 수: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Final status: ") {
    return Some(format!("최종 상태: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Final state hash: ") {
    return Some(format!("최종 상태 해시: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Final state: ") {
    return Some(format!("최종 상태: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Commitments: ") {
    return Some(format!("공약 사항: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Riverside outcomes: ") {
    return Some(format!("리버사이드 결과: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Competitive preview completed ")
    && let Some(n) = rest.strip_suffix(" committed month(s).")
  {
    return Some(format!("경쟁 캠페인 {n}개월 확정 완료."));
  }
  if let Some(rest) = text.strip_prefix("Decision quality: ") {
    return Some(format!("의사결정 품질: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Outcome quality: ") {
    return Some(format!("결과 품질: {rest}"));
  }
  if let Some(rest) = text.strip_prefix("Key lesson: ") {
    return Some(format!("핵심 교훈: {rest}"));
  }

  None
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  #[test]
  fn translates_action_labels_and_preserves_machine_fields() {
    let mut payload = json!({
      "schema_version": "competitive-actions-v1",
      "actions": [
        {
          "id": "hold",
          "label": "Hold",
          "command_template": "hold",
          "delay_label": "Current month proceeds without a new player action"
        }
      ]
    });
    localize_json_ko(&mut payload);
    assert_eq!(payload["schema_version"], "competitive-actions-v1");
    assert_eq!(payload["actions"][0]["id"], "hold");
    assert_eq!(payload["actions"][0]["command_template"], "hold");
    assert_eq!(payload["actions"][0]["label"], "대기 (Hold)");
    assert_eq!(
      payload["actions"][0]["delay_label"],
      "새 플레이어 행동 없이 이번 달을 진행합니다"
    );
  }
}
