// Labels for backend catalog codes and calendar items (codes live in the backend, text here).
import { t, fmtDate, type TKey } from "./i18n/translations";
import type { Break, Period } from "./types";

export type CatalogKind =
  "st" | "sf" | "vv" | "sub" | "q" | "var" | "co" | "bk" | "hol" | "wd" | "wdl";

/** Translated label for a catalog code; falls back to the code itself. */
export function cat(
  kind: CatalogKind,
  code: string | number | null | undefined,
): string {
  if (code === null || code === undefined || code === "") return "";
  const key = `catalog.${kind}_${code}`;
  const text = t(key as TKey);
  return text === key ? String(code) : text;
}

/** Display name of a break: custom label, holiday name or break kind. */
export function breakLabel(b: Break): string {
  if (b.kind === "custom" && b.label) return b.label;
  if (b.kind === "holiday" && b.code) return cat("hol", b.code);
  return cat("bk", b.kind);
}

/** Date range as D.MM.YYYY, collapsed to one date when both ends are equal. */
export function dateRange(from: string, to: string): string {
  if (from === to) return fmtDate(from);
  return t("calendar.range", { from: fmtDate(from), to: fmtDate(to) });
}

/** Short period name: W1 for teaching weeks, Z1 for zjazdy. */
export function periodLabel(p: Pick<Period, "kind" | "index">): string {
  return t(p.kind === "zjazd" ? "calendar.zjazdShort" : "calendar.weekShort", {
    n: p.index,
  });
}

/** School year id shown with a slash, e.g. 2026/2027. */
/** Phase 21: a class's subject as the teacher named it, else the catalog name of its code. */
export function subjectOf(c: {
  subject?: string | null;
  subject_name?: string | null;
}): string {
  return c.subject_name?.trim() || cat("sub", c.subject);
}

export function yearLabel(id: string): string {
  return id.replace("-", "/");
}
