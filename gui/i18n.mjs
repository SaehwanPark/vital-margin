// Browser GUI i18n module (English default, Korean optional)
export const SUPPORTED_LANGUAGES = Object.freeze(["en", "ko"]);
export const DEFAULT_LANGUAGE = "en";
const STORAGE_KEY = "vital_margin_lang";

export function normalizeLanguage(raw) {
  const value = String(raw ?? "").trim().toLowerCase();
  if (value === "ko" || value === "ko-kr" || value === "kr" || value === "korean") {
    return "ko";
  }
  return "en";
}

export function getInitialLanguage() {
  try {
    const params = new URLSearchParams(globalThis.location?.search ?? "");
    const queryLang = params.get("lang");
    if (queryLang) return normalizeLanguage(queryLang);
    const stored = globalThis.localStorage?.getItem(STORAGE_KEY);
    if (stored) return normalizeLanguage(stored);
  } catch {
    // Ignore storage/location access errors in restricted harnesses.
  }
  return globalThis.document?.documentElement?.lang === "ko" ? "ko" : DEFAULT_LANGUAGE;
}

export function setStoredLanguage(lang) {
  const normalized = normalizeLanguage(lang);
  try {
    globalThis.localStorage?.setItem(STORAGE_KEY, normalized);
  } catch {
    // Ignore storage access errors in restricted harnesses.
  }
  return normalized;
}

export function tr(lang, en, ko) {
  return normalizeLanguage(lang) === "ko" ? ko : en;
}

const EXACT_KO = new Map([
  // Header & navigation
  ["Skip to executive briefing", "경영 브리핑으로 건너뛰기"],
  ["Actor-visible executive desktop", "행위자 관측 기반 경영 데스크톱"],
  ["Demo fixture loaded", "데모 픽스처 로드됨"],
  ["See the pressure before choosing the response.", "대응을 선택하기 전에 압박 요인을 먼저 확인하세요."],
  ["Loading read-only presentation…", "읽기 전용 프레젠테이션을 불러오는 중…"],
  [
    "A task workspace for an executive leading a regional nonprofit health system. The host owns visible signals, command legality, and committed results.",
    "지역 비영리 의료 시스템을 이끄는 경영자를 위한 작업 공간입니다. 가시적 신호, 명령 적법성, 확정된 결과는 호스트가 소유합니다.",
  ],
  ["Setup", "설정"],
  ["Brief", "브리핑"],
  ["Decide", "의사결정"],
  ["Resolve", "처리 결과"],
  ["Review", "검토"],
  ["Language", "언어"],
  ["Settings, audio, and help", "설정, 오디오 및 도움말"],
  ["Show additional metrics", "추가 지표 보기"],

  // Task strip & onboarding
  ["Current task", "현재 작업"],
  ["Start or load · 1 of 7", "시작 또는 불러오기 · 1 / 7"],
  [
    "Start or load a session, then review the visible briefing before choosing an action.",
    "세션을 시작하거나 불러온 뒤, 행동을 선택하기 전에 가시적 브리핑을 검토하세요.",
  ],
  ["Build your plan", "계획 세우기"],
  ["Show all first-session steps", "첫 세션 전체 단계 보기"],
  ["Start here", "여기서 시작"],
  ["first-run guidance", "첫 실행 안내"],
  ["Review the visible briefing, then choose an action.", "가시적 브리핑을 검토한 뒤 행동을 선택하세요."],
  ["Review the current briefing", "현재 브리핑 검토하기"],
  ["Start or load a campaign", "캠페인 시작 또는 불러오기"],
  ["Competitive regional market", "경쟁 지역 시장 (Competitive)"],
  ["Stabilization tutorial", "안정화 튜토리얼 (Stabilization)"],
  ["Regional affiliation", "지역 제휴 (Regional Affiliation)"],
  ["Easy", "쉬움 (Easy)"],
  ["Normal", "보통 (Normal)"],
  ["Hard", "어려움 (Hard)"],
  ["Expert", "전문가 (Expert)"],
  ["Start selected session", "선택한 세션 시작"],
  ["Existing session ID", "기존 세션 ID"],
  ["Load existing session", "기존 세션 불러오기"],
  ["A configured host adapter can start or load a session.", "구성된 호스트 어댑터로 세션을 시작하거나 불러올 수 있습니다."],
  [
    "Advanced session controls and host-only checkpoint references are available from Settings, audio, and help.",
    "고급 세션 제어와 호스트 전용 체크포인트 참조는 '설정, 오디오 및 도움말'에서 이용할 수 있습니다.",
  ],
  ["Recovery needed", "복구 필요"],
  ["current session is unchanged", "현재 세션은 변경되지 않았습니다"],
  ["Retry the current host read.", "현재 호스트 읽기를 다시 시도하세요."],
  ["Retry current read", "다시 읽기 시도"],

  // Briefing & Campaign coverage
  ["Executive briefing", "경영 브리핑"],
  ["source-linked alerts", "출처 연결 알림"],
  ["Campaign coverage", "캠페인 진행 현황"],
  ["campaign-specific role", "캠페인별 역할"],
  ["Current campaign stage", "현재 캠페인 단계"],
  ["Stage briefing", "단계 브리핑"],
  ["Show additional campaign signals", "추가 캠페인 신호 보기"],
  ["Visible metrics", "가시적 지표"],
  ["Campaign actors", "캠페인 행위자"],
  ["Show additional actors", "추가 행위자 보기"],
  ["Processes and obligations", "진행 중인 프로세스 및 의무"],
  ["Show additional processes", "추가 프로세스 보기"],
  ["Latest committed transition", "최근 확정된 전환"],
  ["No committed campaign transition is loaded.", "불러온 확정 캠페인 전환이 없습니다."],
  ["Host transition and stage sources remain visible here.", "호스트 전환 및 단계 출처가 여기에 표시됩니다."],
  ["Continue to next brief", "다음 브리핑으로 계속"],
  ["Committed campaign history", "확정된 캠페인 기록"],
  ["Show additional campaign history rows", "추가 캠페인 기록 보기"],
  ["Campaign debrief", "캠페인 사후 분석"],
  ["Show additional debrief lines", "추가 사후 분석 보기"],

  // Regional market & drawer
  ["Regional briefing", "지역 브리핑"],
  ["Regional market", "지역 시장"],
  ["schematic · public signals only", "개략도 · 공개 신호만 표시"],
  ["Show graphical regional board", "그래픽 지역 현황판 보기"],
  ["Visible overlays", "가시적 오버레이"],
  ["Linked visible consequences", "연결된 가시적 결과"],
  [
    "Identity and marker vocabulary: labels and symbols orient the visible map, facility, pressure, and process categories. They do not add hidden information.",
    "식별자 및 표식 어휘: 레이블과 기호는 가시적 지도, 시설, 압박, 프로세스 범주를 안내하며 숨겨진 정보를 추가하지 않습니다.",
  ],
  ["Selected system and facilities", "선택된 의료 시스템 및 시설"],
  ["Close detail", "세부 정보 닫기"],

  // Decide workspace
  ["Actions", "행동 선택"],
  ["Choose an action", "행동을 선택하세요"],
  ["Available actions", "선택 가능한 행동"],
  ["Show more", "더 보기"],
  ["Monthly plan", "월간 계획"],
  ["Check plan", "계획 검증"],
  ["Commit month", "월간 계획 확정"],
  ["Cancel", "취소"],
  ["Add actions to build a plan.", "행동을 추가하여 계획을 구성하세요."],
  ["Technical controls", "기술 제어"],
  ["Send to adapter", "어댑터로 전송"],

  // Resolve workspace
  ["Pending processes", "진행 중인 프로세스"],
  ["visible commitments, not promises", "확정된 약속이 아닌 가시적 진행 사항"],
  ["Monthly result", "월간 결과"],
  ["committed prior month", "직전 확정 월"],
  ["Monthly resolution", "월간 처리 결과"],
  ["No committed resolution loaded.", "불러온 확정 처리 결과가 없습니다."],
  ["Play", "재생"],
  ["Pause", "일시정지"],
  ["Advance one stage", "한 단계 진행"],
  ["Skip to result", "결과로 건너뛰기"],
  ["Review all", "전체 보기"],
  ["Load review", "검토 불러오기"],
  ["Written resolution stages appear here before local pacing begins.", "로컬 재생이 시작되기 전에 문서화된 처리 단계가 여기에 표시됩니다."],
  ["Before decision", "의사결정 전"],
  ["After resolution", "처리 후"],
  ["Direct committed effects", "직접 확정 효과"],
  ["Current observation", "현재 관측"],

  // Review workspace
  ["Committed history and replay", "확정 기록 및 리플레이"],
  ["state-hash output", "상태 해시 출력"],
  ["Previous row", "이전 행"],
  ["Play replay", "리플레이 재생"],
  ["Pause replay", "리플레이 일시정지"],
  ["Next row", "다음 행"],
  ["No committed replay rows yet.", "아직 확정된 리플레이 행이 없습니다."],
  ["Show additional committed transitions", "추가 확정 전환 보기"],
  ["Debrief", "사후 분석"],
  ["retrospective, not a score-only view", "단순 점수표가 아닌 회고 분석"],

  // Utility drawer
  ["Close utility panel", "도구 패널 닫기"],
  ["Accessibility and settings", "접근성 및 설정"],
  ["Written results remain complete.", "문서화된 결과는 항상 전체가 유지됩니다."],
  ["Standard", "표준 (Standard)"],
  ["Large", "크게 (Large)"],
  [
    "Written decisions, observations, results, history, and debrief remain visible at every setting. Low-distraction mode combines reduced motion, Large text, written cue explanations, muted audio, and reduced notifications.",
    "문서화된 의사결정, 관측, 결과, 기록 및 사후 분석은 모든 설정에서 항상 표시됩니다. 저자극 모드는 동작 축소, 큰 글씨, 신호 설명 표시, 오디오 음소거, 알림 축소를 함께 적용합니다.",
  ],
  ["Status language: text and symbol cues are used together", "상태 언어: 텍스트와 기호 신호가 함께 사용됩니다"],
  ["Stable", "안정 (Stable)"],
  ["No visible pressure signal.", "가시적 압박 신호 없음."],
  ["Improving", "개선 중 (Improving)"],
  ["Visible direction is improving.", "가시적 추세가 개선되고 있습니다."],
  ["Watch", "주의 (Watch)"],
  ["Monitor a visible pressure.", "가시적 압박 요인을 주시하세요."],
  ["Uncertain", "불확실 (Uncertain)"],
  ["Information is incomplete.", "정보가 불완전합니다."],
  ["Constrained", "제약됨 (Constrained)"],
  ["A visible constraint is active.", "가시적 제약이 활성화되어 있습니다."],
  ["Delayed", "지연됨 (Delayed)"],
  ["Timing or reporting is delayed.", "일정 또는 보고가 지연되었습니다."],
  ["Critical", "위험 (Critical)"],
  ["Immediate visible pressure.", "즉각적인 가시적 압박이 있습니다."],
  ["Revised", "수정됨 (Revised)"],
  ["Visible information changed.", "가시적 정보가 수정되었습니다."],
  ["Reported", "보고됨 (Reported)"],
  ["Host-reported visible information.", "호스트가 보고한 가시적 정보입니다."],
  ["Asset credits and provenance", "에셋 크레딧 및 출처"],
  ["Loading registered asset credits…", "등록된 에셋 크레딧을 불러오는 중…"],
  ["Registry provenance remains contributor/release information.", "레지스트리 출처 정보는 기여자 및 릴리스 참고용입니다."],

  // Audio panel
  ["Optional audio", "선택적 오디오"],
  ["Audio off; visual and text equivalents are active.", "오디오 꺼짐; 시각 및 텍스트 대체 안내가 활성화되어 있습니다."],
  ["Enable audio", "오디오 활성화"],
  ["Mute audio", "오디오 음소거"],
  ["Full audio", "전체 오디오"],
  ["Cues only", "효과음만"],
  [
    "Audio only emphasizes visible category and timing. Muting, reduced notifications, focus loss, or unavailable browser audio never removes the written result.",
    "오디오는 가시적 범주와 타이밍을 강조할 뿐입니다. 음소거, 알림 축소, 포커스 이동 또는 브라우저 오디오 미지원 시에도 문서화된 결과는 사라지지 않습니다.",
  ],

  // Session management
  ["Session management", "세션 관리"],
  ["host-owned controls", "호스트 소유 제어"],
  ["Save host checkpoint", "호스트 체크포인트 저장"],
  ["Restore host checkpoint", "호스트 체크포인트 복원"],
  ["End session and review debrief", "세션 종료 및 사후 분석 보기"],
  [
    "After each accepted GUI decision, the host requests an autosave through the same host-only checkpoint path. After a browser refresh, recovery may make one host restore attempt using only the stored opaque session ID; manual Load and Restore remain explicit. Explicit Save remains available as a manual retry.",
    "GUI에서 의사결정이 수락될 때마다 호스트는 동일한 호스트 전용 체크포인트 경로를 통해 자동 저장을 요청합니다. 브라우저 새로고침 후에는 저장된 세션 ID만을 사용하여 1회 복원을 시도할 수 있으며, 수동 불러오기/복원 및 명시적 저장도 계속 지원됩니다.",
  ],
  ["Saved checkpoints", "저장된 체크포인트"],
  ["Find saved checkpoints", "저장된 체크포인트 찾기"],
  ["Import reference", "참조 가져오기"],
  [
    "Save contents remain host-only; references contain metadata only. Valid entries can download a host-generated save file.",
    "저장 데이터는 호스트에만 보관되며 참조 파일에는 메타데이터만 포함됩니다. 유효한 항목에서는 호스트가 생성한 저장 파일을 내려받을 수 있습니다.",
  ],

  // Footer
  [
    "Phase 2/3/4/5/6/7/8 viewer, optional audio, and testplay capture: HTML/CSS/JavaScript only. Live or recorded host data remains authoritative; no external assets, fonts, network calls, hidden-state fields, or duplicate simulation state are used here.",
    "Phase 2–8 뷰어, 선택적 오디오 및 테스트플레이 캡처: HTML/CSS/JavaScript 전용. 실시간 또는 기록된 호스트 데이터가 유일한 권위 있는 출처이며, 외부 에셋·폰트·네트워크 호출·숨겨진 상태·중복 시뮬레이션 상태를 사용하지 않습니다.",
  ],

  // First-month stage labels & details
  ["Start or load", "시작 또는 불러오기"],
  ["Use the host to start a competitive session or load an existing session.", "호스트를 통해 경쟁 세션을 시작하거나 기존 세션을 불러오세요."],
  ["Use the host to start a stabilization or regional-affiliation session, or load an existing session.", "호스트를 통해 안정화 또는 지역 제휴 세션을 시작하거나 기존 세션을 불러오세요."],
  ["Inspect the visible market", "가시적 시장 살펴보기"],
  ["Review the visible briefing and market signals.", "가시적 브리핑과 시장 신호를 검토하세요."],
  ["Inspect campaign coverage", "캠페인 진행 현황 살펴보기"],
  ["Review the visible briefing, stage, and signals.", "가시적 브리핑, 단계 및 신호를 검토하세요."],
  ["Choose actions and adjust your plan before checking it.", "계획을 검증하기 전에 행동을 선택하고 조정하세요."],
  ["Check your plan", "계획 검증하기"],
  ["Ask the host to check the current plan.", "호스트에 현재 계획의 검증을 요청하세요."],
  ["Commit the plan the host marked valid.", "호스트가 유효하다고 확인한 계획을 확정하세요."],
  ["Review monthly resolution", "월간 처리 결과 검토"],
  ["Read or skip the committed resolution, direct effects, pending processes, and refreshed observation.", "확정된 처리 결과, 직접 효과, 진행 중 프로세스 및 갱신된 관측을 읽거나 건너뛰세요."],
  ["Continue to the next observation", "다음 관측으로 계속"],
  ["The next actor-visible observation is ready; the host remains authoritative for what changed.", "다음 행위자 관측이 준비되었습니다. 변경 사항의 권위는 호스트에 있습니다."],
  ["Select one visible campaign action.", "가시적인 캠페인 행동 하나를 선택하세요."],
  ["Review the committed stage", "확정된 단계 검토"],
  ["Read the refreshed host envelope, visible consequences, history, and any campaign debrief text.", "갱신된 호스트 응답, 가시적 결과, 기록 및 사후 분석을 확인하세요."],
  ["Continue to the next stage", "다음 단계로 계속"],
  ["The next actor-visible campaign observation is ready; the host remains authoritative for what changed.", "다음 행위자 관측이 준비되었습니다. 변경 사항의 권위는 호스트에 있습니다."],
  ["Review the final debrief", "최종 사후 분석 검토"],
  ["The host session ended; review committed history and debrief text before starting another session.", "호스트 세션이 종료되었습니다. 새 세션을 시작하기 전에 확정 기록과 사후 분석을 검토하세요."],
]);

export function translateUiText(text, lang) {
  if (normalizeLanguage(lang) !== "ko") return text;
  const raw = String(text ?? "");
  const trimmed = raw.trim();
  if (EXACT_KO.has(trimmed)) return EXACT_KO.get(trimmed);
  return raw;
}

const SELECTOR_TRANSLATIONS = [
  ["#skip-to-content", "Skip to executive briefing"],
  [".page-header .eyebrow", "Actor-visible executive desktop"],
  [".page-header h1", "See the pressure before choosing the response."],
  [".page-header .lede", "A task workspace for an executive leading a regional nonprofit health system. The host owns visible signals, command legality, and committed results."],
  ["button[data-workspace-target='setup']", "Setup"],
  ["button[data-workspace-target='brief']", "Brief"],
  ["button[data-workspace-target='decide']", "Decide"],
  ["button[data-workspace-target='resolve']", "Resolve"],
  ["button[data-workspace-target='review']", "Review"],
  ["#language-select-label", "Language"],
  ["#open-utility", "Settings, audio, and help"],
  ["#header-metrics-more summary", "Show additional metrics"],
  ["#first-month-flow-heading", "Current task"],
  ["#briefing-continue", "Build your plan"],
  ["#first-month-flow-more summary", "Show all first-session steps"],
  ["#onboarding-heading", "Start here"],
  ["#onboarding-panel .panel-heading span", "first-run guidance"],
  ["#onboarding-next", "Review the current briefing"],
  ["#session-launch-heading", "Start or load a campaign"],
  ["#session-campaign option[value='competitive-regional-v1']", "Competitive regional market"],
  ["#session-campaign option[value='stabilization-v1']", "Stabilization tutorial"],
  ["#session-campaign option[value='regional-affiliation-v1']", "Regional affiliation"],
  ["#session-difficulty option[value='easy']", "Easy"],
  ["#session-difficulty option[value='normal']", "Normal"],
  ["#session-difficulty option[value='hard']", "Hard"],
  ["#session-difficulty option[value='expert']", "Expert"],
  ["#session-start", "Start selected session"],
  ["#session-load", "Load existing session"],
  ["#recovery-heading", "Recovery needed"],
  ["#recovery-panel .panel-heading span", "current session is unchanged"],
  ["#recovery-retry", "Retry current read"],
  ["#briefing-heading", "Executive briefing"],
  ["#briefing-region .panel-heading span", "source-linked alerts"],
  ["#campaign-coverage-heading", "Campaign coverage"],
  ["#campaign-briefing-heading", "Stage briefing"],
  ["#campaign-briefing-more summary", "Show additional campaign signals"],
  ["#campaign-metric-heading", "Visible metrics"],
  ["#campaign-metric-more summary", "Show additional metrics"],
  ["#campaign-actor-heading", "Campaign actors"],
  ["#campaign-actor-more summary", "Show additional actors"],
  ["#campaign-process-heading", "Processes and obligations"],
  ["#campaign-process-more summary", "Show additional processes"],
  ["#campaign-resolution-heading", "Latest committed transition"],
  ["#campaign-resolution-continue", "Continue to next brief"],
  ["#campaign-history-heading", "Committed campaign history"],
  ["#campaign-history-more summary", "Show additional campaign history rows"],
  ["#campaign-debrief-heading", "Campaign debrief"],
  ["#campaign-debrief-more summary", "Show additional debrief lines"],
  ["#map-heading", "Regional market"],
  [".panel--map .panel-heading span", "schematic · public signals only"],
  [".regional-board-disclosure summary", "Show graphical regional board"],
  [".regional-overlays h3", "Visible overlays"],
  [".consequence-links h3", "Linked visible consequences"],
  [".visual-legend", "Identity and marker vocabulary: labels and symbols orient the visible map, facility, pressure, and process categories. They do not add hidden information."],
  ["#entity-heading", "Selected system and facilities"],
  ["#context-drawer .drawer-close", "Close detail"],
  ["#actions-heading", "Actions"],
  ["#action-preview-more summary", "Show more"],
  ["#action-plan-heading", "Monthly plan"],
  ["#validate-actions", "Check plan"],
  ["#submit-month", "Commit month"],
  ["#cancel-edit", "Cancel"],
  ["#technical-controls summary", "Technical controls"],
  ["#command-form button[type='submit']", "Send to adapter"],
  ["#timeline-heading", "Pending processes"],
  [".panel--timeline .panel-heading span", "visible commitments, not promises"],
  ["#result-heading", "Monthly result"],
  [".panel--result .panel-heading span", "committed prior month"],
  ["#resolution-heading", "Monthly resolution"],
  ["#resolution-play", "Play"],
  ["#resolution-pause", "Pause"],
  ["#resolution-next", "Advance one stage"],
  ["#resolution-skip", "Skip to result"],
  ["#resolution-review", "Review all"],
  ["#load-resolution", "Load review"],
  ["#resolution-before-heading", "Before decision"],
  ["#resolution-after-heading", "After resolution"],
  ["#resolution-effect-heading", "Direct committed effects"],
  ["#resolution-continue", "Continue to next brief"],
  ["#observation-heading", "Current observation"],
  ["#history-heading", "Committed history and replay"],
  ["#history-panel .panel-heading span", "state-hash output"],
  ["#replay-previous", "Previous row"],
  ["#replay-play", "Play replay"],
  ["#replay-pause", "Pause replay"],
  ["#replay-next", "Next row"],
  ["#history-more summary", "Show additional committed transitions"],
  ["#debrief-heading", "Debrief"],
  ["#debrief-region .panel-heading span", "retrospective, not a score-only view"],
  ["#settings-heading", "Settings, audio, and help"],
  ["#utility-drawer .drawer-close", "Close utility panel"],
  ["#settings-panel .panel-heading h3", "Accessibility and settings"],
  ["#settings-text-scale option[value='standard']", "Standard"],
  ["#settings-text-scale option[value='large']", "Large"],
  ["#settings-panel .readiness-detail", "Written decisions, observations, results, history, and debrief remain visible at every setting. Low-distraction mode combines reduced motion, Large text, written cue explanations, muted audio, and reduced notifications."],
  ["#status-language-legend summary", "Status language: text and symbol cues are used together"],
  ["#asset-credits-disclosure summary", "Asset credits and provenance"],
  ["#asset-credits-limit", "Registry provenance remains contributor/release information."],
  ["#audio-heading", "Optional audio"],
  ["#audio-enable", "Enable audio"],
  ["#audio-mute", "Mute audio"],
  ["#audio-mode option[value='full']", "Full audio"],
  ["#audio-mode option[value='cues-only']", "Cues only"],
  ["#audio-equivalent", "Audio only emphasizes visible category and timing. Muting, reduced notifications, focus loss, or unavailable browser audio never removes the written result."],
  ["#session-management-heading", "Session management"],
  ["#session-management-panel .panel-heading span", "host-owned controls"],
  ["#session-save", "Save host checkpoint"],
  ["#session-restore", "Restore host checkpoint"],
  ["#session-end", "End session and review debrief"],
  ["#session-management-panel > .readiness-detail", "After each accepted GUI decision, the host requests an autosave through the same host-only checkpoint path. After a browser refresh, recovery may make one host restore attempt using only the stored opaque session ID; manual Load and Restore remain explicit. Explicit Save remains available as a manual retry."],
  ["#session-checkpoints-heading", "Saved checkpoints"],
  ["#session-checkpoints-refresh", "Find saved checkpoints"],
  ["#session-checkpoint-reference-import", "Import reference"],
  ["#session-checkpoint-status", "Save contents remain host-only; references contain metadata only. Valid entries can download a host-generated save file."],
];

const LABEL_TEXT_NODES = [
  ["label[for='session-campaign']", "Campaign", "캠페인"],
  ["label[for='session-seed']", "Seed", "시드"],
  ["label[for='session-difficulty']", "Difficulty", "난이도"],
  ["label[for='session-id']", "Existing session ID", "기존 세션 ID"],
  ["label[for='resolution-turn']", "Committed turn", "확정 턴"],
  ["label[for='settings-text-scale']", "Text size", "글자 크기"],
  ["label[for='audio-mode']", "Mode", "모드"],
  ["label[for='audio-master-volume']", "Master", "마스터"],
  ["label[for='audio-music-volume']", "Music", "음악"],
  ["label[for='audio-interface-volume']", "Interface", "인터페이스"],
  ["label[for='audio-event-volume']", "Events", "이벤트"],
  ["label[for='audio-ambience-volume']", "Ambience", "환경음"],
  ["label[for='session-checkpoint-reference-file']", "Import checkpoint reference", "체크포인트 참조 가져오기"],
];

const CHECKBOX_LABELS = [
  ["#settings-low-distraction", "Low-distraction mode", "저자극 모드"],
  ["#settings-reduced-motion", "Reduced motion", "동작 축소"],
  ["#settings-text-equivalents", "Show optional cue explanations", "선택적 신호 설명 표시"],
  ["#audio-music-mute", "Music only mute", "배경음악만 음소거"],
  ["#audio-reduced-notifications", "Reduced notifications", "알림 축소"],
];

export function applyStaticDomLanguage(root = globalThis.document, lang = "en") {
  if (!root) return;
  const normalized = normalizeLanguage(lang);
  if (root.documentElement) {
    root.documentElement.lang = normalized;
  }
  if (typeof root.title === "string") {
    root.title = tr(normalized, "Vital Margin — Executive Desktop", "Vital Margin — 경영 데스크톱");
  }

  for (const [selector, enText] of SELECTOR_TRANSLATIONS) {
    const el = root.querySelector?.(selector);
    if (!el) continue;
    el.dataset.i18nEn ??= enText;
    el.textContent = normalized === "ko" ? translateUiText(enText, "ko") : el.dataset.i18nEn;
  }

  for (const [selector, enText, koText] of LABEL_TEXT_NODES) {
    const labelEl = root.querySelector?.(selector);
    if (!labelEl) continue;
    for (const node of labelEl.childNodes ?? []) {
      if (node.nodeType === 3 && node.textContent.trim()) {
        node.textContent = normalized === "ko" ? `${koText} ` : `${enText} `;
        break;
      }
    }
  }

  for (const [inputSelector, enText, koText] of CHECKBOX_LABELS) {
    const inputEl = root.querySelector?.(inputSelector);
    const labelEl = inputEl?.parentElement;
    if (!labelEl) continue;
    for (const node of labelEl.childNodes ?? []) {
      if (node.nodeType === 3 && node.textContent.trim()) {
        node.textContent = normalized === "ko" ? ` ${koText}` : ` ${enText}`;
        break;
      }
    }
  }

  const footer = root.querySelector?.("footer");
  if (footer) {
    const enFooter = "Phase 2/3/4/5/6/7/8 viewer, optional audio, and testplay capture: HTML/CSS/JavaScript only. Live or recorded host data remains authoritative; no external assets, fonts, network calls, hidden-state fields, or duplicate simulation state are used here.";
    footer.dataset.i18nEn ??= enFooter;
    footer.textContent = normalized === "ko" ? translateUiText(enFooter, "ko") : footer.dataset.i18nEn;
  }

  for (const strongEl of root.querySelectorAll?.("#status-language-legend .status-language-list strong") ?? []) {
    strongEl.dataset.i18nEn ??= strongEl.textContent.trim();
    strongEl.textContent = normalized === "ko" ? translateUiText(strongEl.dataset.i18nEn, "ko") : strongEl.dataset.i18nEn;
  }
  for (const smallEl of root.querySelectorAll?.("#status-language-legend .status-language-list small") ?? []) {
    smallEl.dataset.i18nEn ??= smallEl.textContent.trim();
    smallEl.textContent = normalized === "ko" ? translateUiText(smallEl.dataset.i18nEn, "ko") : smallEl.dataset.i18nEn;
  }

  const cmdInput = root.querySelector?.("#command-input");
  if (cmdInput) {
    cmdInput.placeholder = tr(normalized, "Type a canonical command", "표준 명령어를 입력하세요");
  }

  const langSelect = root.querySelector?.("#language-select");
  if (langSelect && langSelect.value !== normalized) {
    langSelect.value = normalized;
  }
}
