// Rozkład materiału in the teacher's own layout (Phase 17, the pilot teacher's ZKR template). Data arrives as
// JSON in sys.inputs.data; strings are inserted as text (never evaluated as markup).
#let d = json(bytes(sys.inputs.data))

#set document(
  title: "Rozkład materiału - " + d.class_line,
  author: d.teacher_name,
  keywords: ("AI-generated", "rozkład materiału", d.school_year, "licencja " + d.licence_id),
)
#set page(
  paper: "a4",
  margin: (x: 2cm, top: 2cm, bottom: 2.2cm),
  footer: [
    #set text(size: 7pt, fill: luma(90))
    #emph(d.ai_notice) \
    #d.footer #h(1fr) #context counter(page).display("1 / 1", both: true)
  ],
)
#set text(font: "DejaVu Sans", size: 10pt, lang: "pl")
#set table(stroke: 0.5pt + luma(120), inset: 4pt)

#align(center)[
  #text(size: 13pt, weight: "bold")[Rozkład materiału: #d.subject] \
  #v(3pt)
  #d.hours_line \
  #text(size: 9pt)[Rok szkolny #d.school_year | nauczyciel: #d.teacher_name]
]
#v(10pt)

#table(
  columns: (2.2cm, 1fr),
  table.header(
    table.cell(fill: rgb("#e4efe9"))[*Nr lekcji*], table.cell(fill: rgb("#e4efe9"))[*Temat lekcji*],
  ),
  ..for l in d.lessons {
    (
      [#l.number], if l.checkpoint [*#l.topic*] else [#l.topic],
    )
  },
)
#v(8pt)
#d.note
