// Phase 10 - podstawa programowa: the current document of the open class (for requirement codes in
// the lesson editor) and the pending update notifications.
import { api } from "./api";
import { forClass, readingsForClass } from "./podstawa-scope";
import type {
  CurriculumDocument,
  CurriculumRequirement,
  CurriculumUpdate,
} from "./types";

export const curriculumStore = $state<{
  doc: CurriculumDocument | null;
  key: string;
}>({ doc: null, key: "" });

/** What a class follows: its approved version, qualification and zakres (Phase 25). */
export interface CurriculumScope {
  qualification?: string | null;
  extended?: boolean;
  version?: string | null;
  /** Stage 3b: the official variant of its podstawa (języki obce, łaciński). */
  variant?: string | null;
  /** Stage 4a: grade and school year - in szkoła podstawowa its text and class band. */
  grade?: number;
  schoolYear?: string;
}

/**
 * Load the document a class follows - its approved version, else the newest one of its subject and
 * school type (null when none is loaded). A missing document only means free-text requirement
 * tags, so a failed request is treated the same way. A vocational class gets its qualification's
 * part only (2026-11-10); a class in zakres podstawowy no `ZR` codes (Phase 25).
 */
export async function loadCurriculum(
  subject: string,
  schoolType: string,
  scope: CurriculumScope = {},
): Promise<void> {
  const {
    qualification,
    extended = false,
    version,
    variant,
    grade,
    schoolYear,
  } = scope;
  const key = `${subject}/${schoolType}/${qualification ?? ""}/${extended}/${version ?? ""}/${variant ?? ""}/${grade ?? ""}/${schoolYear ?? ""}`;
  if (curriculumStore.key === key) return;
  curriculumStore.key = key;
  curriculumStore.doc = null;
  try {
    const params = new URLSearchParams();
    if (version) params.set("version", version);
    if (variant) params.set("variant", variant);
    if (grade) params.set("grade", String(grade));
    if (schoolYear) params.set("school_year", schoolYear);
    const query = params.size ? `?${params}` : "";
    const doc = await api<CurriculumDocument | null>(
      "GET",
      `/api/curriculum/${encodeURIComponent(subject)}/${encodeURIComponent(schoolType)}${query}`,
    );
    if (curriculumStore.key === key)
      curriculumStore.doc = doc && {
        ...doc,
        requirements: forClass(
          doc.requirements,
          qualification,
          extended,
          doc.extended_standalone ?? false,
        ),
        readings: readingsForClass(
          doc.readings ?? [],
          extended,
          doc.extended_standalone ?? false,
        ),
      };
  } catch {
    if (curriculumStore.key === key) curriculumStore.key = "";
  }
}

/** Requirements matching a search by code or text (case-insensitive), at most `limit`. */
export function searchRequirements(
  doc: CurriculumDocument,
  query: string,
  limit = 8,
): CurriculumRequirement[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  return doc.requirements
    .filter(
      (r) =>
        r.code.toLowerCase().includes(q) || r.text.toLowerCase().includes(q),
    )
    .slice(0, limit);
}

/** Pending podstawa updates of the user's classes; an empty list when they cannot be read. */
export async function loadUpdates(): Promise<CurriculumUpdate[]> {
  try {
    return (
      (await api<CurriculumUpdate[]>("GET", "/api/curriculum/updates")) ?? []
    );
  } catch {
    return [];
  }
}
