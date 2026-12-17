// Unit tests for src/lib/podstawa-readings.ts (Phase 25 B3, 2026-12-12: the podstawa's reading lists).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  findListReading,
  readingOptions,
  readingText,
  unitListReadings,
} from "../src/lib/podstawa-readings.ts";
import { readingsForClass } from "../src/lib/podstawa-scope.ts";

const lists = [
  {
    code: "L1",
    list: "Lektura obowiązkowa",
    title: "1. Utwory literackie poznawane w całości",
    obligatory: true,
    items: [
      { code: "L1.1", text: "Jan Parandowski, Mitologia, część I: Grecja;" },
      { code: "L1.2", text: "Bolesław Prus, Lalka;", catalog: "lalka" },
    ],
  },
  {
    code: "L4",
    list: "Lektury uzupełniające",
    obligatory: false,
    note: "W każdej klasie obowiązkowo jest poznawana co najmniej jedna pozycja książkowa…",
    items: [],
  },
  {
    code: "L5",
    list: "Przykładowe lektury uzupełniające",
    title: "Utwory do XIX w.",
    obligatory: false,
    items: [{ code: "L5.22", text: "Zygmunt Krasiński, Nie-Boska komedia;" }],
  },
  {
    code: "ZR L1",
    list: "Lektura obowiązkowa",
    obligatory: true,
    items: [
      {
        code: "ZR L1.1",
        text: "Juliusz Słowacki, Kordian;",
        catalog: "kordian",
      },
    ],
  },
];

const catalogue = [
  { code: "pan_tadeusz", title: "Pan Tadeusz", author: "Adam Mickiewicz" },
  { code: "lalka", title: "Lalka", author: "Bolesław Prus" },
  { code: "kordian", title: "Kordian", author: "Juliusz Słowacki" },
];

test("a class sees its zakres of the lists", () => {
  const codes = (gs) => gs.map((g) => g.code);
  assert.deepEqual(codes(readingsForClass(lists)), ["L1", "L4", "L5"]);
  assert.deepEqual(codes(readingsForClass(lists, true)), [
    "L1",
    "L4",
    "L5",
    "ZR L1",
  ]);
  assert.deepEqual(codes(readingsForClass(lists, true, true)), ["ZR L1"]);
});

test("a lesson's code finds its item by its own code or its catalogue reading", () => {
  assert.equal(findListReading(lists, "L1.1").item.code, "L1.1");
  assert.equal(findListReading(lists, "lalka").item.code, "L1.2");
  assert.equal(findListReading(lists, "lalka").group.obligatory, true);
  assert.equal(findListReading(lists, "pan_tadeusz"), undefined);
  assert.equal(findListReading(undefined, "L1.1"), undefined);
  assert.equal(findListReading(lists, null), undefined);
});

test("the act's list punctuation is left off", () => {
  assert.equal(readingText("Bolesław Prus, Lalka;"), "Bolesław Prus, Lalka");
  assert.equal(
    readingText(" Juliusz Słowacki, Balladyna. "),
    "Juliusz Słowacki, Balladyna",
  );
});

test("the editor offers the lists, then the catalogue's readings no list names", () => {
  const basic = readingOptions(readingsForClass(lists), catalogue);
  assert.deepEqual(
    basic.map((g) => [g.heading, g.obligatory, g.options.map((o) => o.value)]),
    [
      [
        "Lektura obowiązkowa - 1. Utwory literackie poznawane w całości",
        true,
        ["L1.1", "lalka"],
      ],
      [
        "Przykładowe lektury uzupełniające - Utwory do XIX w.",
        false,
        ["L5.22"],
      ],
      ["", false, ["pan_tadeusz", "kordian"]],
    ],
  );
  assert.equal(basic[0].options[1].label, "Bolesław Prus, Lalka");
  // An extended class: the zakres rozszerzony's group repeats the basic headings, so it is marked.
  const ext = readingOptions(readingsForClass(lists, true), catalogue);
  assert.deepEqual(
    ext.map((g) => [g.extended, g.options.map((o) => o.value)]),
    [
      [false, ["L1.1", "lalka"]],
      [false, ["L5.22"]],
      [true, ["kordian"]],
      [false, ["pan_tadeusz"]],
    ],
  );
  // Without lists, the catalogue alone.
  assert.deepEqual(
    readingOptions(undefined, catalogue).map((g) => g.options.length),
    [3],
  );
});

test("a unit lists its lessons' list readings once, in lesson order", () => {
  const lessons = [
    { seq: 3, reading: "L5.22" },
    { seq: 1, reading: "L1.1" },
    { seq: 2, reading: "lalka" },
    { seq: 4, reading: "L1.1" },
    { seq: 5, reading: null },
    { seq: 6, reading: "L9.9" },
  ];
  const isCatalogue = (c) => catalogue.some((r) => r.code === c);
  assert.deepEqual(unitListReadings(lessons, lists, isCatalogue), [
    {
      code: "L1.1",
      text: "Jan Parandowski, Mitologia, część I: Grecja",
      obligatory: true,
    },
    {
      code: "L5.22",
      text: "Zygmunt Krasiński, Nie-Boska komedia",
      obligatory: false,
    },
  ]);
});
