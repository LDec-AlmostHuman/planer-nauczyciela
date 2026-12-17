// Unit tests for src/lib/podstawa-scope.ts (2026-11-10: a class works with its qualification's codes).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  codeOrder,
  forClass,
  qualificationPrefix,
} from "../src/lib/podstawa-scope.ts";

const r = (code) => ({ code, text: code });

test("qualification prefix", () => {
  assert.equal(qualificationPrefix("pgf08"), "PGF.08.");
  assert.equal(qualificationPrefix(null), null);
  assert.equal(qualificationPrefix("x"), null);
});

test("only the class qualification, numbers in order", () => {
  const all = [
    r("PGF.08.2.10"),
    r("PGF.07.1.1"),
    r("PGF.08.2.9"),
    r("PGF.08.1.1"),
  ];
  assert.deepEqual(
    forClass(all, "pgf08").map((x) => x.code),
    ["PGF.08.1.1", "PGF.08.2.9", "PGF.08.2.10"],
  );
  assert.equal(forClass(all, null).length, 4);
  assert.equal(forClass(all, "han01").length, 4);
  assert.ok(codeOrder("I.2", "I.10") < 0 && codeOrder("I.10", "II.1") < 0);
});

test("Phase 25: zakres rozszerzony codes only for an extended class, Roman sections by value", () => {
  const all = [
    r("ZR I.1.2"),
    r("X.1"),
    r("I.1.10"),
    r("ZR I.1.1"),
    r("IX.2"),
    r("I.1.2"),
  ];
  assert.deepEqual(
    forClass(all, null).map((x) => x.code),
    ["I.1.2", "I.1.10", "IX.2", "X.1"],
  );
  assert.deepEqual(
    forClass(all, null, true).map((x) => x.code),
    ["I.1.2", "I.1.10", "IX.2", "X.1", "ZR I.1.1", "ZR I.1.2"],
  );
  assert.ok(codeOrder("IX.1", "X.1") < 0 && codeOrder("XIV.1", "XV.1") < 0);
});

test("Phase 25: a standalone zakres rozszerzony replaces the basic list", () => {
  const all = [r("ZR II.1"), r("I.1.1"), r("ZR I.1.1")];
  assert.deepEqual(
    forClass(all, null, true, true).map((x) => x.code),
    ["ZR I.1.1", "ZR II.1"],
  );
  assert.deepEqual(
    forClass(all, null, false, true).map((x) => x.code),
    ["I.1.1"],
  );
  assert.deepEqual(
    forClass(all, null, true, false).map((x) => x.code),
    ["I.1.1", "ZR I.1.1", "ZR II.1"],
  );
});

test('Phase 25: a joint section (informatyka "I+II") sorts right after its last dział', () => {
  const codes = [
    "ZR III.1",
    "ZR I+II.2",
    "ZR II.4",
    "ZR I+II.1",
    "ZR I.10",
    "ZR II.10",
  ];
  assert.deepEqual([...codes].sort(codeOrder), [
    "ZR I.10",
    "ZR II.4",
    "ZR II.10",
    "ZR I+II.1",
    "ZR I+II.2",
    "ZR III.1",
  ]);
});

test("Phase 25 stage 3: a lettered part comes after every number, as in the backend", () => {
  const codes = [
    "D.1.2",
    "I.F.1",
    "D",
    "VII.5",
    "I.5",
    "D.1",
    "D.1.1",
    "II.1",
    "I.F.2",
  ];
  assert.deepEqual([...codes].sort(codeOrder), [
    "I.5",
    "I.F.1",
    "I.F.2",
    "II.1",
    "VII.5",
    "D",
    "D.1",
    "D.1.1",
    "D.1.2",
  ]);
});
