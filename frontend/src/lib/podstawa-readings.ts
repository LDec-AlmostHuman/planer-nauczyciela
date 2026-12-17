// Phase 25 B3 (2026-12-12, the user: "Yes, for the assistant"): the podstawa's reading lists in
// the plan - a lesson keeps a reading by its code: a catalogue reading's (it has a cover) or a
// list item's own ("L1.1"). These helpers find the item, word it for the page and build the
// lesson editor's choice. Pure - no stores - so the node tests import them.
import type {
  CurriculumReadingGroup,
  CurriculumReadingItem,
} from "./plan-types";

/** A catalogue reading, as the editor needs it. */
export interface CatalogueReading {
  code: string;
  title: string;
  author: string;
}

/** The item a lesson's reading code names - its own code or its catalogue reading's. */
export function findListReading(
  groups: CurriculumReadingGroup[] | undefined,
  code: string | null | undefined,
): { group: CurriculumReadingGroup; item: CurriculumReadingItem } | undefined {
  if (!code) return undefined;
  for (const group of groups ?? []) {
    const item = group.items.find((i) => i.code === code || i.catalog === code);
    if (item) return { group, item };
  }
  return undefined;
}

/** The code a lesson keeps for an item: its catalogue reading's, else its own. */
export function lessonCode(item: CurriculumReadingItem): string {
  return item.catalog || item.code;
}

/** An item's text for the page: the act's list punctuation (";", ".") left off. */
export function readingText(text: string): string {
  return text.trim().replace(/[;.,]+$/, "");
}

/** The headings of a group as one line: "Lektura obowiązkowa - 1. Utwory …". */
export function groupHeading(g: CurriculumReadingGroup): string {
  return [g.list, g.title].filter(Boolean).join(" - ");
}

export interface ReadingOption {
  value: string;
  label: string;
}

export interface ReadingOptionGroup {
  /** The group's headings; empty for the catalogue's other readings. */
  heading: string;
  obligatory: boolean;
  /** The zakres rozszerzony's group - its headings are the basic ones' ("ZR L1"). */
  extended: boolean;
  options: ReadingOption[];
}

/**
 * The lesson editor's choice: the class's lists, group by group (a group without items - a
 * paragraph standing alone - leaves none), then the catalogue's readings no list names. Without
 * lists, the catalogue alone (as before Phase 25 B3).
 */
export function readingOptions(
  groups: CurriculumReadingGroup[] | undefined,
  catalogue: CatalogueReading[],
): ReadingOptionGroup[] {
  const linked = new Set<string>();
  const out: ReadingOptionGroup[] = [];
  for (const g of groups ?? []) {
    if (!g.items.length) continue;
    out.push({
      heading: groupHeading(g),
      obligatory: g.obligatory,
      extended: g.code.startsWith("ZR "),
      options: g.items.map((i) => {
        if (i.catalog) linked.add(i.catalog);
        return { value: lessonCode(i), label: readingText(i.text) };
      }),
    });
  }
  const others = catalogue
    .filter((r) => !linked.has(r.code))
    .map((r) => ({ value: r.code, label: `${r.title} - ${r.author}` }));
  if (others.length)
    out.push({
      heading: "",
      obligatory: false,
      extended: false,
      options: others,
    });
  return out;
}

/**
 * The list readings (no catalogue reading - those show as covers) of a unit's lessons, in lesson
 * order, each once.
 */
export function unitListReadings(
  lessons: { seq: number; reading?: string | null }[],
  groups: CurriculumReadingGroup[] | undefined,
  isCatalogue: (code: string) => boolean,
): { code: string; text: string; obligatory: boolean }[] {
  const seen = new Set<string>();
  const out: { code: string; text: string; obligatory: boolean }[] = [];
  for (const l of [...lessons].sort((a, b) => a.seq - b.seq)) {
    const code = l.reading;
    if (!code || seen.has(code) || isCatalogue(code)) continue;
    const found = findListReading(groups, code);
    if (!found) continue;
    seen.add(code);
    out.push({
      code,
      text: readingText(found.item.text),
      obligatory: found.group.obligatory,
    });
  }
  return out;
}
