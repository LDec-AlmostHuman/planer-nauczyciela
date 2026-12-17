// English - Phase 10 requirement tags and the requirement map (merged into `plan`).
import type { planReqs as source } from "../pl/planReqs";

/** Same keys as the Polish source (spread into `plan`, whose full shape en/plan.ts checks). */
export const planReqs: Record<keyof typeof source, string> = {
  reqTitle: "Core curriculum requirements",
  reqLeadDoc: 'Search for a requirement in "{title}" or add your own.',
  reqLeadFree:
    "No core curriculum is loaded for this subject - describe the requirements in your own words.",
  reqText: "Requirement",
  reqStage: "What we do in this lesson",
  reqAdd: "Add own requirement",
  reqRemove: "Remove requirement",
  reqMax: "A lesson can have at most 6 requirements.",
  reqSearch: "Search the curriculum (code or text)",
  reqNoMatch: "No matching requirements.",
  // Phase 25 B2 (2026-12-12): requirements the act leaves to the teacher.
  reqOptional: "optional",
  reqOptionalHint:
    "Optional requirement: the teacher decides whether to cover it.",
  reqChoice: "to choose",
  reqChoiceHint:
    "Requirement to choose: the teacher picks at least one in the section.",
  reqPick: "Add {code}",
  stage_introduce: "introduction",
  stage_practice: "practice",
  stage_check: "check",
  chip_introduce: "we introduce",
  chip_practice: "we practise",
  chip_check: "we check",
  mapTitle: "Requirement map",
  mapLead:
    "Every requirement with the lessons where it is introduced, practised and checked. Click a lesson number to go to it.",
  mapEmpty:
    "The lessons have no requirements yet. Add them when editing a lesson.",
  mapCount: "Requirements: {n}, with gaps: {gaps}",
  mapNone: "none",
  stageDone: "done",
  gap_introduce: "not introduced",
  gap_practice: "not practised",
  gap_check: "not checked",
  lessonLink: "Go to lesson {n}",
  official: "core curriculum",
};
