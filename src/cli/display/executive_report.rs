use crate::i18n::{cli_language, t};
use crate::model::{PlayerObservation, PolicyCalendar};

use super::style;

fn month_label(calendar: PolicyCalendar) -> String {
  if cli_language().is_ko() {
    format!("{}월", calendar.month_in_year)
  } else {
    calendar.month_name().to_string()
  }
}

fn runway_label(signal: crate::model::CashRunwaySignal) -> &'static str {
  use crate::model::CashRunwaySignal::{Comfortable, Strained, Watch};
  match signal {
    Comfortable => t("COMFORTABLE", "여유(COMFORTABLE)"),
    Watch => t("WATCH", "주의(WATCH)"),
    Strained => t("STRAINED", "긴축(STRAINED)"),
  }
}

pub fn render_executive_report(
  calendar: PolicyCalendar,
  observation: &PlayerObservation,
  ap_remaining: u32,
  ap_budget: u32,
  pc_remaining: u32,
  pc_cap: u32,
) -> Vec<String> {
  let mut lines = Vec::new();

  lines.push("══════════════════════════════════════════════════════════════".to_string());
  lines.push(format!(
    "  {} — {}",
    t("EXECUTIVE REPORT", "경영진 보고서"),
    observation.org_name.to_uppercase()
  ));
  lines.push(
    t(
      &format!(
        "  Year {}, Month {} ({})          Action points remaining: {}/{}",
        calendar.year,
        calendar.month_in_year,
        month_label(calendar),
        ap_remaining,
        ap_budget
      ),
      &format!(
        "  {}년차 {} ({}월)          남은 행동력(AP): {}/{}",
        calendar.year,
        month_label(calendar),
        calendar.month_in_year,
        ap_remaining,
        ap_budget
      ),
    )
    .to_string(),
  );
  lines.push(format!(
    "  {}: {}/{}",
    t("Political capital remaining", "남은 정치자본(PC)"),
    pc_remaining,
    pc_cap
  ));
  lines.push(format!(
    "  {}: {}",
    t("Cash runway", "현금 여력"),
    runway_label(observation.cash_runway_signal)
  ));
  lines.push("══════════════════════════════════════════════════════════════".to_string());
  lines.push(String::new());

  lines.push(style::subsection(t("MARKET SITUATION", "시장 상황")));
  for bullet in &observation.market_bullets {
    lines.push(format!("  • {bullet}"));
  }
  lines.push(String::new());

  lines.push(style::subsection(t(
    "POLICY AND REGULATORY",
    "정책 및 규제",
  )));
  if calendar.is_annual_tick()
    && let Some(review) = &observation.annual_policy_review
  {
    lines.push(format!("  {}", t("Year in review", "연간 검토")));
    for bullet in review {
      lines.push(format!("  • {bullet}"));
    }
    lines.push(String::new());
  }
  for bullet in &observation.policy_bullets {
    lines.push(format!("  • {bullet}"));
  }
  lines.push(String::new());

  lines.push(style::subsection(t(
    "OWN HEALTH SYSTEM STATUS",
    "자사 의료 시스템 현황",
  )));
  lines.push(format!(
    "  • {}: {}",
    t("Reported access index", "보고된 접근성 지수"),
    observation.reported_access_index
  ));
  if let Some((month, prior)) = observation.prior_access_revision {
    lines.push(
      t(
        &format!("  • Prior revision: {prior} in Month {month} (reported)"),
        &format!("  • 이전 수정치: {month}개월차 {prior} (보고됨)"),
      )
      .to_string(),
    );
  }
  lines.push(format!(
    "  • {}: {}",
    t("Reported quality index", "보고된 질 지수"),
    observation.reported_quality_index
  ));
  lines.push(
    t(
      &format!(
        "  • Prior-month operations: treated {}/{} demand units ({} unmet)",
        observation.monthly_treated_volume,
        observation.monthly_demand,
        observation.monthly_unmet_demand
      ),
      &format!(
        "  • 전월 운영 실적: 전체 수요 {demand} 중 {treated}건 진료 ({unmet}건 미충족)",
        treated = observation.monthly_treated_volume,
        demand = observation.monthly_demand,
        unmet = observation.monthly_unmet_demand
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Prior-month finances: revenue {}, operating cost {}, margin {:+}",
        observation.monthly_operating_revenue,
        observation.monthly_operating_cost,
        observation.monthly_operating_margin
      ),
      &format!(
        "  • 전월 재무 실적: 수익 {}, 운영비 {}, 영업수지 {:+}",
        observation.monthly_operating_revenue,
        observation.monthly_operating_cost,
        observation.monthly_operating_margin
      ),
    )
    .to_string(),
  );
  // Hierarchical staffing allocation: ICU first, Obstetrics second, beds third, Cardiology fourth, Psychiatric fifth, clinics sixth (for physicians), ED last
  let target_nurses_icu = observation.icu_capacity;
  let nurses_icu = observation.nurses.min(target_nurses_icu);
  let remaining_nurses_obs = (observation.nurses - nurses_icu).max(0);

  let target_nurses_obs = (observation.obstetrics_capacity + 1) / 2;
  let nurses_obs = remaining_nurses_obs.min(target_nurses_obs);
  let remaining_nurses_ms = (remaining_nurses_obs - nurses_obs).max(0);

  let target_nurses_beds = (observation.staffed_beds + 4) / 5;
  let nurses_beds = remaining_nurses_ms.min(target_nurses_beds);
  let remaining_nurses_cardio = (remaining_nurses_ms - nurses_beds).max(0);

  let target_nurses_cardio = (observation.cardiology_capacity + 2) / 3;
  let nurses_cardio = remaining_nurses_cardio.min(target_nurses_cardio);
  let remaining_nurses_psych = (remaining_nurses_cardio - nurses_cardio).max(0);

  let target_nurses_psych = (observation.psychiatric_capacity + 3) / 4;
  let nurses_psych = remaining_nurses_psych.min(target_nurses_psych);
  let remaining_nurses_neuro = (remaining_nurses_psych - nurses_psych).max(0);

  let target_nurses_neuro = (observation.neurology_capacity + 2) / 3;
  let nurses_neuro = remaining_nurses_neuro.min(target_nurses_neuro);
  let remaining_nurses_oncology = (remaining_nurses_neuro - nurses_neuro).max(0);

  let target_nurses_oncology = (observation.oncology_capacity + 2) / 3;
  let nurses_oncology = remaining_nurses_oncology.min(target_nurses_oncology);
  let remaining_nurses_infusion = (remaining_nurses_oncology - nurses_oncology).max(0);

  let target_nurses_infusion = (observation.infusion_capacity + 3) / 4;
  let nurses_infusion = remaining_nurses_infusion.min(target_nurses_infusion);
  let remaining_nurses_asc = (remaining_nurses_infusion - nurses_infusion).max(0);

  let target_nurses_asc = (observation.asc_capacity + 1) / 2;
  let nurses_asc = remaining_nurses_asc.min(target_nurses_asc);
  let remaining_nurses_ed = (remaining_nurses_asc - nurses_asc).max(0);

  let target_nurses_ed = (observation.emergency_capacity + 1) / 2;
  let nurses_ed = remaining_nurses_ed.min(target_nurses_ed);

  let target_physicians_icu = (observation.icu_capacity + 1) / 2;
  let physicians_icu = observation.physicians.min(target_physicians_icu);
  let remaining_physicians_obs = (observation.physicians - physicians_icu).max(0);

  let target_physicians_obs = (observation.obstetrics_capacity + 4) / 5;
  let physicians_obs = remaining_physicians_obs.min(target_physicians_obs);
  let remaining_physicians_cardio = (remaining_physicians_obs - physicians_obs).max(0);

  let target_physicians_cardio = (observation.cardiology_capacity + 7) / 8;
  let physicians_cardio = remaining_physicians_cardio.min(target_physicians_cardio);
  let remaining_physicians_psych = (remaining_physicians_cardio - physicians_cardio).max(0);

  let target_physicians_psych = (observation.psychiatric_capacity + 9) / 10;
  let physicians_psych = remaining_physicians_psych.min(target_physicians_psych);
  let remaining_physicians_neuro = (remaining_physicians_psych - physicians_psych).max(0);

  let target_physicians_neuro = (observation.neurology_capacity + 5) / 6;
  let physicians_neuro = remaining_physicians_neuro.min(target_physicians_neuro);
  let remaining_physicians_oncology = (remaining_physicians_neuro - physicians_neuro).max(0);

  let target_physicians_oncology = (observation.oncology_capacity + 7) / 8;
  let physicians_oncology = remaining_physicians_oncology.min(target_physicians_oncology);
  let remaining_physicians_infusion = (remaining_physicians_oncology - physicians_oncology).max(0);

  let target_physicians_infusion = (observation.infusion_capacity + 14) / 15;
  let physicians_infusion = remaining_physicians_infusion.min(target_physicians_infusion);
  let remaining_physicians_asc = (remaining_physicians_infusion - physicians_infusion).max(0);

  let target_physicians_asc = (observation.asc_capacity + 3) / 4;
  let physicians_asc = remaining_physicians_asc.min(target_physicians_asc);
  let remaining_physicians_op = (remaining_physicians_asc - physicians_asc).max(0);

  let target_physicians_outpatient = (observation.outpatient_capacity + 9) / 10;
  let physicians_outpatient = remaining_physicians_op.min(target_physicians_outpatient);
  let remaining_physicians_ed = (remaining_physicians_op - physicians_outpatient).max(0);

  let target_physicians_ed = (observation.emergency_capacity + 3) / 4;
  let physicians_ed = remaining_physicians_ed.min(target_physicians_ed);

  let mut eff_icu = observation
    .icu_capacity
    .min(nurses_icu)
    .min(physicians_icu * 2);
  let mut eff_obs = observation
    .obstetrics_capacity
    .min(nurses_obs * 2)
    .min(physicians_obs * 5);
  let mut eff_beds = observation.staffed_beds.min(nurses_beds * 5);
  let mut eff_cardio = observation
    .cardiology_capacity
    .min(nurses_cardio * 3)
    .min(physicians_cardio * 8);
  let mut eff_psych = observation
    .psychiatric_capacity
    .min(nurses_psych * 4)
    .min(physicians_psych * 10);
  let mut eff_oncology = observation
    .oncology_capacity
    .min(nurses_oncology * 3)
    .min(physicians_oncology * 8);
  let mut eff_infusion = observation
    .infusion_capacity
    .min(nurses_infusion * 4)
    .min(physicians_infusion * 15);
  let mut eff_neuro = observation
    .neurology_capacity
    .min(nurses_neuro * 3)
    .min(physicians_neuro * 6);
  let mut eff_asc = observation
    .asc_capacity
    .min(nurses_asc * 2)
    .min(physicians_asc * 4);
  let mut eff_clinics = observation
    .outpatient_capacity
    .min(physicians_outpatient * 10);
  let mut eff_emergency = observation
    .emergency_capacity
    .min(nurses_ed * 2)
    .min(physicians_ed * 4);

  if observation.rna_strike_active {
    eff_icu /= 2;
    eff_obs /= 2;
    eff_beds /= 2;
    eff_cardio /= 2;
    eff_psych /= 2;
    eff_oncology /= 2;
    eff_infusion /= 2;
    eff_neuro /= 2;
    eff_asc /= 2;
    eff_clinics /= 2;
    eff_emergency /= 2;
  }

  // ED Boarding Calculation
  let critical_admissions = (observation.staffed_beds + 19) / 20;
  let boarded_patients = (critical_admissions - eff_icu).max(0);
  eff_emergency = (eff_emergency - boarded_patients).max(0);

  // Cardiology ED Boarding & Diversion Calculation
  let cardiology_demand = (observation.cardiology_capacity + 9) / 10;
  let cardiology_overflow = (cardiology_demand - eff_cardio).max(0);
  let boarded_cardio = cardiology_overflow.min(eff_emergency);
  eff_emergency = (eff_emergency - boarded_cardio).max(0);
  let diverted_cardio = (cardiology_overflow - boarded_cardio).max(0);

  // Psychiatric ED Boarding & Diversion Calculation
  let psychiatric_demand = (observation.psychiatric_capacity + 9) / 10;
  let psychiatric_overflow = (psychiatric_demand - eff_psych).max(0);
  let boarded_psych = psychiatric_overflow.min(eff_emergency);
  eff_emergency = (eff_emergency - boarded_psych).max(0);
  let diverted_psych = (psychiatric_overflow - boarded_psych).max(0);

  // Oncology ED Boarding & Diversion Calculation
  let oncology_demand = (observation.oncology_capacity + 9) / 10;
  let oncology_overflow = (oncology_demand - eff_oncology).max(0);
  let boarded_oncology = oncology_overflow.min(eff_emergency);
  eff_emergency = (eff_emergency - boarded_oncology).max(0);
  let diverted_oncology = (oncology_overflow - boarded_oncology).max(0);

  // Neurology ED Boarding & Diversion Calculation
  let neurology_demand = (observation.neurology_capacity + 7) / 8;
  let neurology_overflow = (neurology_demand - eff_neuro).max(0);
  let boarded_neuro = neurology_overflow.min(eff_emergency);
  eff_emergency = (eff_emergency - boarded_neuro).max(0);
  let diverted_neuro = (neurology_overflow - boarded_neuro).max(0);

  // Infusion Center Deferral Calculation
  let infusion_demand = (observation.infusion_capacity + 4) / 5;
  let deferred_infusion = (infusion_demand - eff_infusion).max(0);

  // ASC Deferral Calculation
  let asc_demand = (observation.asc_capacity + 7) / 8;
  let deferred_asc = (asc_demand - eff_asc).max(0);

  // Obstetric Diversion Calculation
  let obstetric_demand = (observation.obstetrics_capacity + 9) / 10;
  let diverted_patients = (obstetric_demand - eff_obs).max(0);

  lines.push(
    t(
      &format!(
        "  • Inpatient beds: {} (effective: {}) | Nurses: {}",
        observation.staffed_beds, eff_beds, observation.nurses
      ),
      &format!(
        "  • 입원 병상: {} (실효: {}) | 간호사: {}명",
        observation.staffed_beds, eff_beds, observation.nurses
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Outpatient capacity: {} units (effective: {}) | Physicians: {}",
        observation.outpatient_capacity, eff_clinics, observation.physicians
      ),
      &format!(
        "  • 외래 역량: {}단위 (실효: {}) | 의사: {}명",
        observation.outpatient_capacity, eff_clinics, observation.physicians
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • ICU capacity: {} beds (effective: {})",
        observation.icu_capacity, eff_icu
      ),
      &format!(
        "  • 중환자실(ICU) 역량: {}병상 (실효: {})",
        observation.icu_capacity, eff_icu
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Obstetrics capacity: {} beds (effective: {})",
        observation.obstetrics_capacity, eff_obs
      ),
      &format!(
        "  • 산부인과 역량: {}병상 (실효: {})",
        observation.obstetrics_capacity, eff_obs
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Cardiology capacity: {} beds (effective: {})",
        observation.cardiology_capacity, eff_cardio
      ),
      &format!(
        "  • 심장내과 역량: {}병상 (실효: {})",
        observation.cardiology_capacity, eff_cardio
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Psychiatric capacity: {} beds (effective: {})",
        observation.psychiatric_capacity, eff_psych
      ),
      &format!(
        "  • 정신건강의학과 역량: {}병상 (실효: {})",
        observation.psychiatric_capacity, eff_psych
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Oncology capacity: {} beds (effective: {})",
        observation.oncology_capacity, eff_oncology
      ),
      &format!(
        "  • 종양내과 역량: {}병상 (실효: {})",
        observation.oncology_capacity, eff_oncology
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Infusion Center capacity: {} bays (effective: {})",
        observation.infusion_capacity, eff_infusion
      ),
      &format!(
        "  • 주사치료센터 역량: {}석 (실효: {})",
        observation.infusion_capacity, eff_infusion
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • Neurology capacity: {} beds (effective: {})",
        observation.neurology_capacity, eff_neuro
      ),
      &format!(
        "  • 신경과 역량: {}병상 (실효: {})",
        observation.neurology_capacity, eff_neuro
      ),
    )
    .to_string(),
  );
  lines.push(
    t(
      &format!(
        "  • ASC capacity: {} bays (effective: {})",
        observation.asc_capacity, eff_asc
      ),
      &format!(
        "  • 외래수술센터(ASC) 역량: {}실 (실효: {})",
        observation.asc_capacity, eff_asc
      ),
    )
    .to_string(),
  );
  if diverted_patients > 0 {
    lines.push(
      t(
        &format!("  • Obstetric diversion: {} patients", diverted_patients),
        &format!("  • 산부인과 환자 전원(우회): {}명", diverted_patients),
      )
      .to_string(),
    );
  }
  if boarded_patients > 0 {
    lines.push(
      t(
        &format!("  • ED boarding: {} patients", boarded_patients),
        &format!("  • 응급실 체류(보딩): {}명", boarded_patients),
      )
      .to_string(),
    );
  }
  if boarded_cardio > 0 {
    lines.push(
      t(
        &format!("  • Cardiology ED boarding: {} patients", boarded_cardio),
        &format!("  • 심장내과 응급실 체류: {}명", boarded_cardio),
      )
      .to_string(),
    );
  }
  if diverted_cardio > 0 {
    lines.push(
      t(
        &format!("  • Cardiology diversion: {} patients", diverted_cardio),
        &format!("  • 심장내과 환자 전원: {}명", diverted_cardio),
      )
      .to_string(),
    );
  }
  if boarded_psych > 0 {
    lines.push(
      t(
        &format!("  • Psychiatric ED boarding: {} patients", boarded_psych),
        &format!("  • 정신건강의학과 응급실 체류: {}명", boarded_psych),
      )
      .to_string(),
    );
  }
  if diverted_psych > 0 {
    lines.push(
      t(
        &format!("  • Psychiatric diversion: {} patients", diverted_psych),
        &format!("  • 정신건강의학과 환자 전원: {}명", diverted_psych),
      )
      .to_string(),
    );
  }
  if boarded_oncology > 0 {
    lines.push(
      t(
        &format!("  • Oncology ED boarding: {} patients", boarded_oncology),
        &format!("  • 종양내과 응급실 체류: {}명", boarded_oncology),
      )
      .to_string(),
    );
  }
  if diverted_oncology > 0 {
    lines.push(
      t(
        &format!("  • Oncology diversion: {} patients", diverted_oncology),
        &format!("  • 종양내과 환자 전원: {}명", diverted_oncology),
      )
      .to_string(),
    );
  }
  if boarded_neuro > 0 {
    lines.push(
      t(
        &format!("  • Neurology ED boarding: {} patients", boarded_neuro),
        &format!("  • 신경과 응급실 체류: {}명", boarded_neuro),
      )
      .to_string(),
    );
  }
  if diverted_neuro > 0 {
    lines.push(
      t(
        &format!("  • Neurology diversion: {} patients", diverted_neuro),
        &format!("  • 신경과 환자 전원: {}명", diverted_neuro),
      )
      .to_string(),
    );
  }
  if deferred_infusion > 0 {
    lines.push(
      t(
        &format!(
          "  • Infusion sessions deferred: {} patients",
          deferred_infusion
        ),
        &format!("  • 주사치료 일정 연기: {}명", deferred_infusion),
      )
      .to_string(),
    );
  }
  if deferred_asc > 0 {
    lines.push(
      t(
        &format!(
          "  • Outpatient surgery procedures deferred: {} patients",
          deferred_asc
        ),
        &format!("  • 외래수술 일정 연기: {}명", deferred_asc),
      )
      .to_string(),
    );
  }
  lines.push(
    t(
      &format!(
        "  • Emergency capacity: {} bays (effective: {})",
        observation.emergency_capacity, eff_emergency
      ),
      &format!(
        "  • 응급실 역량: {}병상 (실효: {})",
        observation.emergency_capacity, eff_emergency
      ),
    )
    .to_string(),
  );
  lines.push(format!(
    "  • {}: {}",
    t("Administrative staff", "행정 인력"),
    observation.admins
  ));
  lines.push(format!(
    "  • {}: {}",
    t("Workforce trust", "인력 신뢰"),
    observation.workforce_trust_summary
  ));
  lines.push(format!(
    "  • {}: {}",
    t("Community trust", "지역사회 신뢰"),
    observation.community_trust_summary
  ));
  lines.push(format!(
    "  • {}: {}",
    t("In-flight", "진행 중 프로젝트"),
    observation.in_flight_projects
  ));
  lines.push(String::new());

  lines.push(style::subsection(t(
    "STRATEGY CONSULTANT NOTES — Advisory, not binding",
    "전략 자문 노트 — 권고 사항이며 구속력 없음",
  )));
  for option in &observation.consultant_options {
    lines.push(
      t(
        &format!("  • Option {} — {}:", option.label, option.title),
        &format!("  • 선택지 {} — {}:", option.label, option.title),
      )
      .to_string(),
    );
    for bullet in &option.tradeoff_bullets {
      lines.push(format!("      {bullet}."));
    }
  }
  lines.push(String::new());

  lines.push(style::subsection(t("INTELLIGENCE GAPS", "정보 공백")));
  for bullet in &observation.intel_gaps {
    lines.push(format!("  • {bullet}"));
  }
  lines.push("══════════════════════════════════════════════════════════════".to_string());

  lines
}
