// 2026-11-10 (user: "make all match the new podstawa"): a vocational class works with its own
// qualification's part of the podstawa - technik reklamy PGF.08 classes see only PGF.08 codes.
// Same rule as the server (`domain::plan::official`): no matching codes - the whole document.
import type {
  CurriculumReadingGroup,
  CurriculumRequirement,
} from "./plan-types";

/** Code prefix of a qualification: `pgf08` -> `PGF.08.`; null when the code has no number. */
export function qualificationPrefix(
  q: string | null | undefined,
): string | null {
  const m = /^([a-z]+)(\d+)$/i.exec(q ?? "");
  return m ? `${m[1].toUpperCase()}.${m[2]}.` : null;
}

/** Phase 25: code prefix of a zakres rozszerzony requirement (`ZR I.1.1`, the CKE style). */
export const EXTENDED_PREFIX = "ZR ";

/** Value of a Roman section number ("IV" -> 4); NaN when the part is not one. */
function roman(s: string): number {
  const v: Record<string, number> = { I: 1, V: 5, X: 10, L: 50, C: 100 };
  if (!/^[IVXLC]+$/.test(s)) return NaN;
  let total = 0;
  for (let i = 0; i < s.length; i++)
    total += v[s[i]] < (v[s[i + 1]] ?? 0) ? -v[s[i]] : v[s[i]];
  return total;
}

/** A joint section ("I+II", informatyka) sorts right after its last dział. */
function partValue(p: string): number {
  if (p.includes("+")) {
    const parts = p.split("+").map(roman);
    return parts.some(Number.isNaN) ? NaN : parts[parts.length - 1] + 0.5;
  }
  const n = Number(p);
  return Number.isInteger(n) ? n : roman(p);
}

/**
 * Compare codes part by part, numbers as numbers ("PGF.08.2.9" before "PGF.08.2.10"), Roman
 * section numbers by value ("IX.1" before "X.1"), zakres rozszerzony after the basic codes.
 * A part that is neither (2026-12-11: "D" of a block, "F" of the optional requirements) comes
 * after every number, as in the backend's `code_order` - "I.F.1" after "I.5", "D.1" after "VII.5".
 */
export function codeOrder(a: string, b: string): number {
  const xa = a.startsWith(EXTENDED_PREFIX);
  const xb = b.startsWith(EXTENDED_PREFIX);
  if (xa !== xb) return xa ? 1 : -1;
  const pa = a.replace(EXTENDED_PREFIX, "").split(".").filter(Boolean);
  const pb = b.replace(EXTENDED_PREFIX, "").split(".").filter(Boolean);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    if (pa[i] === undefined) return -1;
    if (pb[i] === undefined) return 1;
    const [na, nb] = [partValue(pa[i]), partValue(pb[i])];
    const [va, vb] = [
      Number.isNaN(na) ? Infinity : na,
      Number.isNaN(nb) ? Infinity : nb,
    ];
    const d =
      va !== vb
        ? va < vb
          ? -1
          : 1
        : pa[i] < pb[i]
          ? -1
          : pa[i] > pb[i]
            ? 1
            : 0;
    if (d !== 0) return d;
  }
  return 0;
}

/**
 * The class's requirements, in code order: its qualification's part, and (Phase 25) the zakres
 * rozszerzony codes only when the subject is taught in the extended range - and those alone when
 * the document's zakres rozszerzony is a list of its own (`standalone`: biologia, chemia, fizyka),
 * as `domain::plan::official::for_class`.
 */
export function forClass(
  all: CurriculumRequirement[],
  qualification: string | null | undefined,
  extended = false,
  standalone = false,
): CurriculumRequirement[] {
  const prefix = qualificationPrefix(qualification);
  const own = prefix ? all.filter((r) => r.code.startsWith(prefix)) : [];
  const list = (own.length ? own : all).filter((r) => {
    const ext = r.code.startsWith(EXTENDED_PREFIX);
    return extended ? ext || !standalone : !ext;
  });
  return [...list].sort((a, b) => codeOrder(a.code, b.code));
}

/**
 * Phase 25 B3: the class's part of the reading lists, as of its requirements (the server's
 * `domain::plan::readings::for_class`): the zakres rozszerzony's groups ("ZR L1") only for an
 * extended class; with a zakres rozszerzony standing alone, only those for it.
 */
export function readingsForClass(
  all: CurriculumReadingGroup[],
  extended = false,
  standalone = false,
): CurriculumReadingGroup[] {
  return all.filter((g) => {
    const ext = g.code.startsWith(EXTENDED_PREFIX);
    return extended ? ext || !standalone : !ext;
  });
}
