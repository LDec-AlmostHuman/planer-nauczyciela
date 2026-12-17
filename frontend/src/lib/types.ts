// API types (mirror the Rust structs).
import type { Reading } from "./programme-types";
import type { ClassProfile, MaterialStyle } from "./studio-types";

export type Role = "super_admin" | "school_admin" | "teacher";
/** Phase 21: how much of the studio the user sees; switched in the header. */
export type UiLevel = "simple" | "standard" | "advanced";
export type AccessState =
  "not_installed" | "active" | "warning" | "final_warning" | "locked";

export interface User {
  id: string;
  school_id: string | null;
  email: string;
  full_name: string;
  role: Role;
  must_change_password: boolean;
  ui_level: UiLevel;
  /** Phase 21: the wzór of each material last chosen - the default for the next lesson. */
  material_styles?: Record<string, MaterialStyle>;
}

export interface LicenceView {
  state: AccessState;
  covered_until: string | null;
  days_left: number | null;
  next_starts: string | null;
  clock_tampered: boolean;
  today: string;
  /** Phase 24 E: a school's licence or an individual teacher's (older demo recordings lack it). */
  holder?: LicenceHolder;
}

/** Phase 24 E: who holds the licence. */
export type LicenceHolder = "school" | "teacher";

export interface Me {
  user: User;
  school_name: string | null;
  licence: LicenceView | null;
}

export interface LicenceSummary {
  id: string;
  kind: "school_year" | "summer";
  valid_from: string;
  valid_to: string;
  max_teachers: number;
  /** Phase 24 E. */
  holder?: LicenceHolder;
}

/** True when the school can use the full application. */
export function hasAccess(l: LicenceView | null): boolean {
  if (!l) return true;
  return (
    !l.clock_tampered &&
    ["active", "warning", "final_warning"].includes(l.state)
  );
}

// Phase 02 - classes and calendar.

export type BreakKind =
  "christmas" | "ferie" | "easter" | "holiday" | "dyrektor" | "custom";

export interface Break {
  from: string;
  to: string;
  kind: BreakKind;
  code?: string;
  label?: string;
}

export type Pattern =
  | { type: "weekly"; per_weekday: number[] }
  | { type: "zjazd"; sessions: { date: string; hours: number }[] };

export interface CalendarInput {
  start: string;
  end: string;
  pattern: Pattern;
  breaks: Break[];
}

export interface Slot {
  seq: number;
  n: number;
  date: string;
}

export interface Period {
  index: number;
  kind: "week" | "zjazd";
  start: string;
  end: string;
  slots: Slot[];
}

export interface Schedule {
  periods: Period[];
  total_slots: number;
  teaching_periods: number;
  calendar_weeks: number;
  skipped: { date: string; kind: string }[];
}

export type Cohort = "sep" | "feb";

export interface ClassInput {
  name: string;
  subject: string;
  /** Phase 21: the subject as the teacher names it; `subject` stays the podstawa's catalog code. */
  subject_name?: string;
  school_type: string;
  study_form: string;
  grade: number;
  profile?: string;
  qualification?: string;
  /** Phase 25 stage 3b: the official variant of the subject's podstawa ("Wariant"; języki obce, łaciński). */
  variant?: string | null;
  voivodeship: string;
  school_year: string;
  cohort: Cohort;
  graduating: boolean;
  curriculum_version?: string;
  calendar: CalendarInput;
  /** Phase 24 E: the class's real school ("Szkoła"), on its documents in place of the licence's name. */
  school_name?: string;
}

export interface ClassData extends ClassInput {
  id: string;
  teacher_id: string;
  teacher_name: string;
  created_at: string;
  updated_at: string;
  /** Demo only: fictional student names of the showcase class (absent for real classes). */
  demo_roster?: string[];
  /** Phase 08: anonymous class profile for the lesson studio (`profile` is the subject profile text). */
  studio_profile?: ClassProfile | null;
  /** Phase 24 D: this class's copy for the next school year, when one was made. */
  next_year?: NextYear | null;
  /** Phase 24 D: archived - out of the lists and the pickers, under "Archiwum". */
  archived?: boolean;
}

/** Phase 24 D: the copy of a class for the next school year. */
export interface NextYear {
  id: string;
  school_year: string;
  /** The old class still shows the notice about it (until "Zostaw"). */
  notice: boolean;
}

export interface ClassSummary {
  id: string;
  name: string;
  subject: string;
  subject_name?: string | null;
  profile?: string | null;
  school_type: string;
  grade: number;
  school_year: string;
  teacher_name: string;
  total_slots: number;
  teaching_periods: number;
  /** Phase 24 D: archived (pickers leave it out; older demo recordings lack it). */
  archived?: boolean;
  /** Phase 24 E: the class's school (the class list groups by it). */
  school_name?: string | null;
}

export interface SchoolYear {
  id: string;
  start: string;
  end: string;
  graduating_end: string;
  feb_start: string;
}

export interface Reference {
  school_types: string[];
  study_forms: string[];
  voivodeships: string[];
  subjects: string[];
  qualifications: string[];
  school_years: SchoolYear[];
  readings: Reading[];
  /** Phase 25 stage 3b: the subjects whose podstawa has official variants, with them; stage 3c:
   * per school type (`variants.bs2.angielski`). */
  variants?: Record<string, Record<string, string[]>>;
  /** Phase 25 stage 3d: per school type, the subjects with a podstawa loaded. */
  podstawa_subjects?: Record<string, string[]>;
  /** Stage 4a: szkoła podstawowa's rule of which text a class follows - per class school type,
   * the first school year of the new text for grades 1-8, under "*" or a subject's own key
   * (`catalog::primary::table`). */
  new_text_from?: Record<string, Record<string, (number | null)[]>>;
  /** Stage 4b: per document school type, the first and last class that follow edukacja
   * wczesnoszkolna (`catalog::primary::EARLY_GRADES`) - they choose no variant. */
  early_grades?: Record<string, [number, number]>;
  /** Stage 4d: the new primary text's level for each old-text language variant, for a class
   * copied to a year of the new text (`catalog::variants::NEW_TEXT_LEVELS`). */
  new_text_levels?: Record<string, string>;
}

export interface CalendarDefaults {
  start: string;
  end: string;
  breaks: Break[];
}

// Phase 03 - programme generation types live in their own module.
export * from "./programme-types";

// Phase 10 - year plan 2.0 (status, reserve, requirement map, podstawa updates).
export * from "./plan-types";

// Phase 06 - API keys for school systems (secret is returned only once, on creation).
export interface ApiKey {
  id: string;
  name: string;
  prefix: string;
  created_at: string;
  last_used_at: string | null;
  revoked_at: string | null;
}
