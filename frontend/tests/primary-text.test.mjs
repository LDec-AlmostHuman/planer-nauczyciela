// Phase 25 stage 4a (2026-12-11): szkoła podstawowa follows the new text (2026/378) from 2026/2027
// in classes I and IV and a class more each year; the form picks the variants of the text its
// class follows, from the reference's rule (catalog::primary::table).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  classVariants,
  keptVariant,
  podstawaText,
} from "../src/lib/classes.ts";

const reference = {
  new_text_from: {
    sp: {
      "*": [2026, 2027, 2028, 2026, 2027, 2028, 2029, 2030],
      ksztalcenie_obronne: [2026, 2027, 2028, 2026, 2027, 2028, 2029, 2027],
    },
    sp_dor: { "*": [2023, 2024, 2025, 2026, 2027, 2028, 2029, 2030] },
  },
};
const cls = (school_type, subject, grade, school_year) => ({
  school_type,
  subject,
  grade,
  school_year,
});

test("a primary class follows the new text from its year on", () => {
  assert.equal(
    podstawaText(reference, cls("sp", "polski", 4, "2026/2027")),
    "sp",
  );
  assert.equal(
    podstawaText(reference, cls("sp", "polski", 5, "2026/2027")),
    "sp_2017",
  );
  assert.equal(
    podstawaText(reference, cls("sp", "polski", 5, "2027/2028")),
    "sp",
  );
  assert.equal(
    podstawaText(reference, cls("sp_dor", "polski", 7, "2028/2029")),
    "sp_2017",
  );
  assert.equal(
    podstawaText(reference, cls("sp_dor", "polski", 7, "2029/2030")),
    "sp",
  );
});

test("a subject of its own rule, and other school types, unchanged", () => {
  assert.equal(
    podstawaText(reference, cls("sp", "ksztalcenie_obronne", 8, "2027/2028")),
    "sp",
  );
  assert.equal(
    podstawaText(reference, cls("sp", "polski", 8, "2027/2028")),
    "sp_2017",
  );
  assert.equal(
    podstawaText(reference, cls("lo", "polski", 1, "2026/2027")),
    "lo",
  );
  assert.equal(podstawaText(null, cls("sp", "polski", 4, "2026/2027")), "sp");
});

// Stage 4b (2026-12-11): classes I-III follow edukacja wczesnoszkolna, which has no levels.
test("classes I-III choose no variant, class IV of the new text chooses its level", () => {
  const r = {
    ...reference,
    variants: {
      sp: { angielski: ["a2", "b1", "a1", "a1p"] },
      lo: { angielski: ["iii1"] },
    },
    early_grades: { sp: [1, 3] },
  };
  assert.deepEqual(
    classVariants(r, cls("sp", "angielski", 1, "2026/2027")),
    [],
  );
  assert.deepEqual(
    classVariants(r, cls("sp", "angielski", 3, "2028/2029")),
    [],
  );
  assert.deepEqual(classVariants(r, cls("sp", "angielski", 4, "2026/2027")), [
    "a2",
    "b1",
    "a1",
    "a1p",
  ]);
  assert.deepEqual(
    classVariants(r, cls("sp", "angielski", 5, "2026/2027")),
    [],
  );
  assert.deepEqual(classVariants(r, cls("lo", "angielski", 1, "2026/2027")), [
    "iii1",
  ]);
});

// Stage 4c (2026-12-11): the old text has variants of its own in classes IV-VIII and, like the
// new one, none in classes I-III.
test("a class of the old text chooses its variant, none in classes I-III", () => {
  const r = {
    ...reference,
    variants: {
      sp: { angielski: ["a2", "b1", "a1", "a1p"] },
      sp_2017: { angielski: ["ii1", "ii2", "ii1dj", "ii2dj"] },
    },
    early_grades: { sp: [1, 3], sp_2017: [1, 3] },
  };
  assert.deepEqual(classVariants(r, cls("sp", "angielski", 5, "2026/2027")), [
    "ii1",
    "ii2",
    "ii1dj",
    "ii2dj",
  ]);
  assert.deepEqual(
    classVariants(r, cls("sp", "angielski", 2, "2026/2027")),
    [],
  );
});

// Stage 4d (2026-12-12): "Przenieś na nowy rok szkolny" keeps the grade, so a primary class's copy
// may follow the new text; the dialog tells the teacher before the move.
test("the move tells a class whose copy follows the new text", async () => {
  const { newTextMove } = await import("../src/lib/classes.ts");
  const ref = {
    ...reference,
    new_text_from: {
      ...reference.new_text_from,
      sp: {
        ...reference.new_text_from.sp,
        edb: [2026, 2027, 2028, 2026, 2027, 2028, 2029, 2027],
      },
    },
    new_text_levels: { ii1: "a2", ii2: "a1", ii1dj: "a2", ii2dj: "a1p" },
  };
  const c = (subject, grade, variant = null) => ({
    ...cls("sp", subject, grade, "2026/2027"),
    variant,
  });
  assert.deepEqual(newTextMove(ref, c("polski", 5), "2027/2028"), {
    level: null,
    edb: false,
  });
  assert.deepEqual(newTextMove(ref, c("angielski", 5, "ii1dj"), "2027/2028"), {
    level: "a2",
    edb: false,
  });
  assert.deepEqual(newTextMove(ref, c("edb", 8), "2027/2028"), {
    level: null,
    edb: true,
  });
  assert.equal(newTextMove(ref, c("polski", 4), "2027/2028"), null);
  assert.equal(newTextMove(ref, c("polski", 8), "2027/2028"), null);
  assert.equal(
    newTextMove(ref, { ...c("polski", 1), school_type: "lo" }, "2027/2028"),
    null,
  );
  assert.equal(newTextMove(null, c("polski", 5), "2027/2028"), null);
});

test("the form keeps a class's variant until the reference is there", () => {
  const r = {
    ...reference,
    variants: {
      sp: { angielski: ["a2", "b1", "a1", "a1p"] },
      sp_2017: { angielski: ["ii1", "ii2", "ii1dj", "ii2dj"] },
      lo: { angielski: ["iii1", "iiidj", "iii20", "iii2"] },
    },
    early_grades: { sp: [1, 3], sp_2017: [1, 3] },
  };
  const c = { ...cls("sp", "angielski", 5, "2026/2027"), variant: "ii1dj" };
  // Before the reference loads: unchanged (it used to be cleared, then set to "ii1").
  assert.equal(keptVariant(null, c), "ii1dj");
  assert.equal(keptVariant(r, c), "ii1dj");
  assert.equal(
    keptVariant(r, {
      ...cls("lo", "angielski", 2, "2026/2027"),
      variant: "iii2",
    }),
    "iii2",
  );
  // Not one of the text's variants: the first; a new class: the first; no variants: none.
  assert.equal(keptVariant(r, { ...c, variant: "a2" }), "ii1");
  assert.equal(keptVariant(r, { ...c, variant: null }), "ii1");
  assert.equal(keptVariant(r, { ...c, grade: 2 }), null);
  assert.equal(keptVariant(r, { ...c, subject: "polski" }), null);
});
