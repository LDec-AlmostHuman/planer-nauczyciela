// Map backend error codes to translation keys.
import { ApiError } from "./api";
import { t, type TKey } from "./i18n/translations";

const MAP: Record<string, TKey> = {
  network: "common.errorNetwork",
  bad_credentials: "auth.badCredentials",
  password_change_required: "auth.changeLead",
  password_too_short: "auth.passwordTooShort",
  bad_current_password: "auth.badCurrentPassword",
  licence_malformed: "licence.malformed",
  licence_invalid: "licence.invalid",
  licence_wrong_school: "licence.wrongSchool",
  licence_locked: "licence.lockedTitle",
  email_taken: "admin.emailTaken",
  invalid_user: "admin.invalidUser",
  teacher_limit_reached: "admin.teacherLimit",
  invalid_key_name: "apikeys.errInvalidName",
  calendar_invalid_range: "calendar.errInvalidRange",
  calendar_no_lessons: "calendar.errNoLessons",
  unknown_school_year: "calendar.errUnknownYear",
  invalid_class: "classes.errInvalid",
  invalid_dzialy: "classes.dzialyInvalid",
  // Phase 24 D: the next school year.
  class_moved: "classes.errMoved",
  class_busy: "classes.errBusy",
  next_year_unknown: "classes.errNextYearUnknown",
  not_found: "common.notFound",
  too_many_attempts: "common.tooManyAttempts",
  demo_readonly: "common.demoReadonly",
  programme_busy: "programme.errBusy",
  podstawa_missing: "programme.errPodstawaMissing",
  outline_sum_mismatch: "programme.errSumMismatch",
  // Phase 21: "Utwórz nowy rozkład".
  invalid_scope: "programme.errInvalidScope",
  invalid_hours: "programme.errInvalidHours",
  invalid_semester: "programme.errInvalidSemester",
  outline_missing: "programme.errOutlineMissing",
  lessons_missing: "exports.errLessonsMissing",
  materials_missing: "materials.errMissing",
  invalid_materials: "materials.errInvalid",
  invalid_lesson: "programme.errInvalidLesson",
  gateway_unavailable: "programme.errGateway",
  gateway_licence_rejected: "programme.errGatewayLicence",
  gateway_budget_exceeded: "programme.errGatewayBudget",
  generation_failed: "common.errorGeneric",
  studio_busy: "studio.errBusy",
  // Phase 22: the answer pasted from the teacher's own chat.
  paste_empty: "studio.errPasteEmpty",
  paste_not_json: "studio.errPasteNotJson",
  paste_cut: "studio.errPasteCut",
  paste_too_long: "studio.errPasteTooLong",
  paste_no_material: "studio.errPasteNoMaterial",
  paste_no_unit: "programme.errPasteNoUnit",
  chat_not_waiting: "studio.errChatNotWaiting",
  // Phase 20: a quick change the model would not make.
  proposal_unchanged: "studio.errProposalUnchanged",
  design_missing: "studio.errDesignMissing",
  invalid_design: "studio.errInvalidDesign",
  source_too_large: "studio.errSourceTooLarge",
  source_unsupported: "studio.errSourceUnsupported",
  source_extract_failed: "studio.errSourceExtract",
  invalid_source: "studio.errInvalidSource",
  invalid_profile: "studio.errInvalidProfile",
  invalid_proposal: "studio.errInvalidProposal",
  invalid_tweak: "studio.errInvalidTweak",
  invalid_answers: "studio.errInvalidAnswers",
  material_doc_error: "studio.errMaterialDocError",
  final_not_ready: "studio.errFinalNotReady",
  final_failed: "studio.errFinalFailed",
  invalid_note: "studio.errInvalidNote",
  invalid_variant: "common.errorGeneric",
  invalid_material: "studio.errInvalidMaterial",
  proposal_missing: "studio.errProposalMissing",
  material_locked: "studio.errMaterialLocked",
  item_locked: "studio.errItemLocked",
  invalid_path: "studio.errInvalidPath",
  no_versions: "studio.errNoVersions",
  impact_missing: "studio.errImpactMissing",
  // Phase 10 - year plan 2.0.
  invalid_reserve: "plan.errInvalidReserve",
  no_reserve: "plan.errNoReserve",
  lesson_done: "plan.errLessonDone",
  done_after: "plan.errDoneAfter",
  not_removable: "plan.errNotRemovable",
  // Phase 22: plans without a timetable (C2), topics of several hours (C3).
  plan_no_dates: "plan.errNoDates",
  block_unit_start: "plan.errBlockUnitStart",
  block_too_long: "plan.errBlockTooLong",
  // Phase 11 - student round (CR-04).
  // Phase 12: any switched-off feature (student round, multimedia, roster, grading).
  feature_disabled: "common.featureDisabled",
  round_closed: "round.errClosed",
  round_full: "pupil.errFull",
  round_has_answers: "round.errHasAnswers",
  invalid_round: "round.errInvalid",
  invalid_response: "pupil.errInvalid",
  rate_limited: "pupil.errRateLimited",
  // Phase 23 Stage 1 - the pupils' module (sharing, the class code, "Sala lekcyjna").
  share_not_ready: "pupils.errNotReady",
  share_no_class: "pupils.errNoClass",
  invalid_meeting_url: "pupils.errMeetingUrl",
  invalid_expiry: "pupils.errExpiry",
  class_code_missing: "pupils.errNoCode",
  // Phase 23 Stage 2: register numbers and PINs.
  invalid_seat_count: "homework.errCount",
  unknown_seat: "homework.errUnknownSeat",
  // Phase 23 Stage 3: adapting to each pupil.
  invalid_needs: "adaptation.errNeeds",
  invalid_needs_note: "adaptation.errNote",
  wrong_pin: "homework.errWrongPin",
  no_pupil: "homework.errNoPupil",
  invalid_homework: "homework.errInvalid",
  homework_empty: "homework.errEmpty",
  invalid_window: "homework.errWindow",
  invalid_minutes: "homework.errMinutes",
  homework_started: "homework.errStarted",
  homework_pack_not_ready: "homework.errPackNotReady",
  exam_too_long: "homework.errExamTooLong",
  homework_closed: "homework.errClosed",
  homework_not_started: "homework.errNotStarted",
  time_over: "homework.errTimeOver",
  invalid_grade: "homework.errGrade",
  homework_not_submitted: "homework.errNotSubmitted",
  ai_chat: "homework.errAiChat",
  paste_no_grade: "homework.errPasteNoGrade",
  // Phase 23 Stage 3 - the pupils' own versions of a lesson.
  versions_not_shared: "versions.errNotShared",
  versions_lesson_changed: "versions.errLessonChanged",
  versions_no_study: "versions.noStudy",
  paste_no_versions: "versions.errNoVersions",
  // Step A5 - the pupils' own versions of a homework.
  tasks_changed: "versions.errTasksChanged",
  version_not_ready: "versions.errNotReady",
  homework_not_adapted: "homework.errNotAdapted",
  // Phase 23 Stage 3 - a pupil's report.
  report_no_data: "report.noData",
  suggestion_answered: "report.errAnswered",
  paste_no_report: "report.errNoReport",
  // Phase 12 - class roster (CR-01) and grading (CR-02).
  invalid_student: "roster.errInvalid",
  no_scale: "grading.errNoScale",
  invalid_scale: "grading.errInvalidScale",
  invalid_assessment: "grading.errInvalidAssessment",
  invalid_entry: "grading.errInvalidEntry",
  // Phase 21 - own Claude / OpenAI key, provider limits.
  provider_key_rejected: "ai.errKeyRejected",
  ai_key_missing: "ai.errKeyMissing",
  own_keys_disabled: "ai.errOwnKeysDisabled",
  ai_provider_unavailable: "ai.errProviderUnavailable",
  ai_model_invalid: "ai.errModelInvalid",
  ai_key_invalid: "ai.errKeyInvalid",
  ai_key_required: "ai.errKeyRequired",
  ai_key_storage_off: "ai.errStorageOff",
  provider_rate_limited: "ai.errRateLimited",
  provider_quota: "ai.errQuota",
  provider_spend_limit: "ai.errSpendLimit",
  provider_unreachable: "ai.errUnreachable",
};

/** Phase 20 (the pilot teacher, 2026-11-18): fields of an unreadable request, as the teacher sees them. */
const FIELDS: [string, TKey][] = [
  ["calendar.start", "calendar.start"],
  ["calendar.end", "calendar.end"],
  ["calendar.pattern", "calendar.weeklyTitle"],
  ["calendar.breaks", "calendar.breaksTitle"],
  ["grade", "classes.grade"],
  ["name", "classes.name"],
  ["school_year", "classes.schoolYear"],
  ["voivodeship", "classes.voivodeship"],
];

/** The label of a request field (`calendar.breaks[0].to` -> the breaks), or null. */
export function fieldLabel(field: string | undefined): string | null {
  if (!field) return null;
  const hit = FIELDS.find(
    ([prefix]) =>
      field === prefix ||
      field.startsWith(`${prefix}.`) ||
      field.startsWith(`${prefix}[`),
  );
  return hit ? t(hit[1]).replace(/\s*\(.*\)\s*$/, "") : null;
}

/** User-facing message for any thrown error. */
export function errorText(e: unknown): string {
  const code = e instanceof ApiError ? e.code : "internal";
  if (code === "invalid_input") {
    const label = fieldLabel((e as ApiError).field);
    return label
      ? t("common.errInvalidField", { field: label })
      : t("common.errInvalidInput");
  }
  return t(MAP[code] ?? "common.errorGeneric");
}

/** Phase 20 (the pilot teacher saw "Animacja: generation_failed"): a failed job's error code as text. In the
 * studio a failed generation means the model's answer was unusable - said so, not as a code. */
export function jobErrorText(
  code: string | null | undefined,
  studio = false,
  stage = "proposal",
): string {
  // Phase 27: the same code for a material, a slide or a question - not "the proposal".
  if (studio && code === "proposal_unchanged" && stage !== "proposal")
    return t("studio.errMaterialUnchanged");
  if (studio && (code === "generation_failed" || !code))
    return t("studio.errJobFailed");
  return t(MAP[code ?? ""] ?? "common.errorGeneric");
}
