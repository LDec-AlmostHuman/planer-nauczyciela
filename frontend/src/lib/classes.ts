// Class editor helpers: blank class, API payload cleanup, Phase 21's minimal form (the pilot teacher's five
// fields: school type, profile, grade, lesson length, subject typed in).
import type { TKey } from "./i18n/translations";
import type {
  CalendarInput,
  ClassData,
  ClassInput,
  Pattern,
  Reference,
} from "./types";

/** School types that teach towards a vocational qualification. */
export const VOCATIONAL = ["technikum", "bs1", "bs2", "kkz", "policealna"];

/** Phase 25 stage 4a (2026-12-11): the document school type a class's podstawa is stored under -
 * in szkoła podstawowa the new text (`sp`) or the old one (`sp_2017`) by its grade and school
 * year, from the reference's rule (`catalog::primary`, the one source); elsewhere its own. */
export function podstawaText(
  reference: Pick<Reference, "new_text_from"> | null,
  c: Pick<ClassInput, "school_type" | "subject" | "grade" | "school_year">,
): string {
  const rule = reference?.new_text_from?.[c.school_type];
  if (!rule) return c.school_type;
  const from = (rule[c.subject] ?? rule["*"])?.[c.grade - 1];
  return from != null && parseInt(c.school_year, 10) >= from ? "sp" : "sp_2017";
}

/** Phase 25 stage 4d (2026-12-12): what the move tells a primary class whose copy for `year`
 * follows the new text (`catalog::primary::crosses`, the same rule from the reference): the new
 * text's level for its old language variant, and whether it is an EDB class (class VIII follows
 * kształcenie obronne from 2027/2028); null when the copy keeps its text. */
export function newTextMove(
  reference: Pick<Reference, "new_text_from" | "new_text_levels"> | null,
  c: Pick<
    ClassInput,
    "school_type" | "subject" | "grade" | "school_year" | "variant"
  >,
  year: string,
): { level: string | null; edb: boolean } | null {
  if (
    !reference ||
    podstawaText(reference, c) ===
      podstawaText(reference, { ...c, school_year: year })
  )
    return null;
  const level = c.variant
    ? (reference.new_text_levels?.[c.variant] ?? null)
    : null;
  return { level, edb: c.subject === "edb" };
}

/** Default weekly pattern: no lessons on any day (Mon..Sun). */
export function emptyWeekly(): number[] {
  return [0, 0, 0, 0, 0, 0, 0];
}

/** A blank class for the "new class" form. */
export function newClass(): ClassInput {
  return {
    name: "",
    subject: "",
    subject_name: "",
    school_type: "",
    study_form: "dzienna",
    grade: 1,
    profile: "",
    qualification: "",
    voivodeship: "",
    school_year: "",
    cohort: "sep",
    graduating: false,
    calendar: {
      start: "",
      end: "",
      pattern: { type: "weekly", per_weekday: emptyWeekly() },
      breaks: [],
    },
  };
}

/** Editable part of a stored class. 2026-12-12 (found while taking the v8 manual's screenshots):
 * it left out the class's "Wariant" (Phase 25) and "Szkoła" (Phase 24 E), so the edit form
 * showed the first variant and an empty school, and saving stored both - every field the form
 * edits must be here. */
export function toInput(c: ClassData): ClassInput {
  return {
    name: c.name,
    subject: c.subject,
    subject_name: c.subject_name ?? "",
    school_type: c.school_type,
    study_form: c.study_form,
    grade: c.grade,
    profile: c.profile ?? "",
    qualification: c.qualification ?? "",
    voivodeship: c.voivodeship,
    school_year: c.school_year,
    cohort: c.cohort,
    graduating: c.graduating,
    curriculum_version: c.curriculum_version,
    calendar: c.calendar,
    variant: c.variant ?? null,
    school_name: c.school_name ?? "",
  };
}

const num = (v: unknown): number => Math.max(0, Math.floor(Number(v) || 0));

/** Calendar as the backend expects it: whole numbers, no half-filled rows. */
export function cleanCalendar(c: CalendarInput): CalendarInput {
  const p = c.pattern;
  const pattern: Pattern =
    p.type === "weekly"
      ? {
          type: "weekly",
          per_weekday: emptyWeekly().map((_, i) => num(p.per_weekday[i])),
        }
      : {
          type: "zjazd",
          sessions: p.sessions
            .filter((s) => s.date)
            .map((s) => ({ date: s.date, hours: num(s.hours) })),
        };
  const breaks = c.breaks.filter((b) => b.from && b.to);
  return { start: c.start, end: c.end, pattern, breaks };
}

/** Phase 21 (the pilot teacher: "Klasa - tu tylko III, I, Czy V z rozwijanego menu"): grades as Roman numerals. */
const ROMAN = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII"];
export function roman(grade: number): string {
  return ROMAN[grade] ?? String(grade);
}

/** Name of a class the teacher did not name: grade and profile, e.g. "III technik reklamy". */
export function autoName(c: Pick<ClassInput, "grade" | "profile">): string {
  return [roman(num(c.grade)), c.profile?.trim()]
    .filter(Boolean)
    .join(" ")
    .slice(0, 40);
}

const norm = (s: string): string => s.toLowerCase().replace(/\s+/g, " ").trim();

/** Phase 21 (the pilot teacher: "Przedmiot – tu nauczyciel wpisuje"): the catalog code the podstawa is found
 * by, for the subject the teacher typed. `labels` maps codes to their names.
 * - A catalog name or code picks its code (`exact`).
 * - A name containing one ("Język polski - rozszerzenie") picks it too, the longest first.
 * - Otherwise vocational schools keep "marketing i reklama", the catalog's vocational focus
 *   (PGF.07/08), and other schools "inny". */
/** Phase 25 stage 4b (2026-12-11): the variants a class may choose - those of the text it
 * follows (`podstawaText`), none in the classes that follow edukacja wczesnoszkolna (the
 * reference's `early_grades`, from `catalog::primary`). */
export function classVariants(
  reference: Pick<
    Reference,
    "new_text_from" | "variants" | "early_grades"
  > | null,
  c: Pick<ClassInput, "school_type" | "subject" | "grade" | "school_year">,
): string[] {
  const text = podstawaText(reference, c);
  const early = reference?.early_grades?.[text];
  if (early && c.grade >= early[0] && c.grade <= early[1]) return [];
  return reference?.variants?.[text]?.[c.subject] ?? [];
}

/** The variant the class form keeps (Phase 25, 2026-12-12): none for a subject without
 * variants, the class's own when it is one of them, else the first (the most common). Before
 * the reference is loaded nothing is known, so the class's own stays - the form used to decide
 * on an empty list first, and opening a class with "II.1.DJ" or "III.2" switched it to the
 * first variant, which saving then stored. */
export function keptVariant(
  reference: Pick<
    Reference,
    "new_text_from" | "variants" | "early_grades"
  > | null,
  c: Pick<
    ClassInput,
    "school_type" | "subject" | "grade" | "school_year" | "variant"
  >,
): string | null {
  if (!reference) return c.variant ?? null;
  const variants = classVariants(reference, c);
  if (!variants.length) return null;
  return c.variant && variants.includes(c.variant) ? c.variant : variants[0];
}

export function guessSubject(
  text: string,
  schoolType: string,
  labels: Record<string, string>,
): { code: string; exact: boolean } {
  const typed = norm(text);
  if (!typed) return { code: "", exact: false };
  const entries = Object.entries(labels);
  const exact = entries.find(
    ([code, name]) => norm(name) === typed || code === typed,
  );
  if (exact) return { code: exact[0], exact: true };
  const inside = entries
    .filter(([code, name]) => code !== "inny" && typed.includes(norm(name)))
    .sort((a, b) => b[1].length - a[1].length)[0];
  if (inside) return { code: inside[0], exact: false };
  return {
    code: VOCATIONAL.includes(schoolType) ? "marketing_reklama" : "inny",
    exact: false,
  };
}

/** Class as the backend expects it: optional fields omitted when empty; an unnamed class is
 * named after its grade and profile (Phase 21). */
export function cleanClass(c: ClassInput): ClassInput {
  const vocational = VOCATIONAL.includes(c.school_type);
  return {
    ...c,
    name: c.name.trim() || autoName(c),
    subject_name: c.subject_name?.trim() || undefined,
    grade: num(c.grade),
    profile: c.profile?.trim() || undefined,
    // Phase 24 E: the class's school, optional.
    school_name: c.school_name?.trim() || undefined,
    // Phase 24 B: a code, or the teacher's own name ("inna (wpisz)").
    qualification:
      vocational && c.qualification?.trim()
        ? c.qualification.trim()
        : undefined,
    calendar: cleanCalendar(c.calendar),
  };
}

const isDate = (s: string | undefined): boolean =>
  /^\d{4}-\d{2}-\d{2}$/.test(s ?? "");

/** Fields the class cannot be saved without, as their label keys (Phase 20, 2026-11-18: the pilot teacher's
 * "Zapisz klasę" ended in "Coś poszło nie tak" - an emptied date reached the server unreadable).
 * Checked before sending, so the page names the fields. Emptied numbers already become 0
 * (`cleanClass`). Phase 21: the name (filled in from grade and profile), the voivodeship and the
 * timetable are optional - a year plan asks for the timetable when it is started. */
export function missingFields(c: ClassInput): TKey[] {
  const out: TKey[] = [];
  if (!c.subject) out.push("classes.subject");
  if (!c.school_type) out.push("classes.schoolType");
  if (!(Number(c.grade) >= 1)) out.push("classes.grade");
  if (!c.school_year) out.push("classes.schoolYear");
  if (!isDate(c.calendar.start)) out.push("calendar.start");
  if (!isDate(c.calendar.end)) out.push("calendar.end");
  return out;
}
