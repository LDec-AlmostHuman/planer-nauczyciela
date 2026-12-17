// API types for Phase 10 - year plan 2.0: lesson status, reserve and lost slots (reflow),
// requirement tags and map, versioned podstawa programowa with update notifications.
import type { Lesson } from "./programme-types";

export type LessonStatus = "planned" | "done" | "revisit";
export const LESSON_STATUSES: LessonStatus[] = ["planned", "done", "revisit"];

/** Stage of a requirement in a lesson: introduced, practised or checked. */
export type ReqStage = "introduce" | "practice" | "check";
export const REQ_STAGES: ReqStage[] = ["introduce", "practice", "check"];

/** Requirement tag of a lesson; `code` is null for free-text tags (no podstawa loaded). */
export interface Req {
  code: string | null;
  text: string;
  stage: ReqStage;
}

/** A slot where the planned lesson did not take place (`n` = occurrence within the day). */
export interface LostSlot {
  date: string;
  n: number;
  reason: string | null;
}

/** Calendar slots, lessons laid on them, reserve left (`free`) and lost slots. */
export interface Plan {
  slots: number;
  lessons: number;
  free: number;
  lost: LostSlot[];
  /** Phase 22: the class has a timetable (lessons have dates). */
  dated?: boolean;
  /** Phase 22: lessons the calendar has no room for (without a date). */
  beyond?: number;
}

/** Answer of every reflowing action: the plan and all lessons in their new places. */
export interface PlanState {
  plan: Plan;
  lessons: Lesson[];
}

export interface RequirementMapItem {
  key: string;
  code: string | null;
  text: string;
  /** True when the code comes from the loaded podstawa programowa. */
  official: boolean;
  introduce: number[];
  practice: number[];
  check: number[];
  done: Record<ReqStage, boolean>;
}

export interface RequirementMap {
  items: RequirementMapItem[];
  gaps: { key: string; missing: ReqStage[] }[];
}

export interface CurriculumRequirement {
  code: string;
  text: string;
  /** Phase 25 B2: the act's word when it leaves the requirement to the teacher. */
  optional?: "fakultatywne" | "do wyboru" | null;
}

/** Phase 25 B3: one item of a podstawa's reading list, word for word. */
export interface CurriculumReadingItem {
  /** "L1.5" ("ZR L1.3" in the zakres rozszerzony). */
  code: string;
  /** As the act prints it, "Adam Mickiewicz, Dziady cz. III;". */
  text: string;
  /** The catalogue reading it is (with a cover): a lesson keeps that code. */
  catalog?: string | null;
}

/** Phase 25 B3: a group of a reading list - the items under one heading of the act. */
export interface CurriculumReadingGroup {
  code: string;
  /** "Lektura obowiązkowa"; none for a paragraph standing alone. */
  list?: string | null;
  /** "1. Utwory literackie poznawane w całości". */
  title?: string | null;
  /** The act makes the list obligatory. */
  obligatory: boolean;
  /** The act's words under the heading that are no item. */
  note?: string | null;
  items: CurriculumReadingItem[];
}

/** Current podstawa programowa document of a subject and school type, with its requirements. */
export interface CurriculumDocument {
  id: string;
  subject: string;
  school_type: string;
  version: string;
  title: string;
  source_url: string;
  published: string;
  /** Phase 25: the zakres rozszerzony is a list of its own (biologia, chemia, fizyka). */
  extended_standalone?: boolean;
  requirements: CurriculumRequirement[];
  /** Phase 25 B3: its reading lists (polski, kaszubski, etyka, filozofia, łacina). */
  readings?: CurriculumReadingGroup[];
}

/** A newer podstawa version waiting for the teacher's decision on one programme. */
export interface CurriculumUpdate {
  id: string;
  programme_id: string;
  class_id: string;
  class_name: string;
  document: {
    version: string;
    title: string;
    source_url: string;
    published: string;
  };
  diff: {
    added: CurriculumRequirement[];
    removed: CurriculumRequirement[];
    changed: { code: string; old: string; new: string }[];
  };
  affected: { seq: number; topic: string; codes: string[] }[];
  created_at: string;
}
