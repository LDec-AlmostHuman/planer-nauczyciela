// Rozkład materiału (PDF). Data arrives as JSON in sys.inputs.data; strings are inserted as
// text (never evaluated as markup).
#let d = json(bytes(sys.inputs.data))

#set document(
  title: "Rozkład materiału - " + d.class_line,
  author: d.teacher_name,
  keywords: ("AI-generated", "rozkład materiału", d.school_year, "licencja " + d.licence_id),
)
#set page(
  paper: "a4",
  flipped: true,
  margin: (x: 1.5cm, top: 1.5cm, bottom: 2cm),
  footer: [
    #set text(size: 7pt, fill: luma(90))
    #emph(d.ai_notice) \
    #d.footer #h(1fr) #context counter(page).display("1 / 1", both: true)
  ],
)
#set text(font: "DejaVu Sans", size: 8.5pt, lang: "pl")
#set table(stroke: 0.4pt + luma(170), inset: 4pt)

#text(size: 16pt, weight: "bold")[Rozkład materiału]
#v(2pt)
#d.class_line \
Rok szkolny #d.school_year | nauczyciel: #d.teacher_name | liczba godzin: #d.lessons.len()
#if d.summary != "" [ #v(2pt) #emph(d.summary) ]
#v(6pt)

// Phase 16 (the pilot teacher): without plan tracking the rozkład is topics and hours, not days.
#let dated = d.plan_tracking
#let cols = if dated { (1.6cm, 1cm, 1.9cm, 1fr, 7cm, 4cm) } else { (0.9cm, 1fr, 1.1cm, 6cm, 5.5cm, 3.6cm) }
#let heads = if dated {
  ([#d.period_word], [Nr], [Data], [Temat], [Cele], [Praca domowa])
} else {
  ([Nr], [Temat], [Godz.], [Cele], [Wymagania podstawy programowej], [Nawiązania do kultury])
}

#table(
  columns: cols,
  table.header(
    ..heads.map(c => table.cell(fill: rgb("#e4efe9"))[*#c*]),
  ),
  ..for u in d.units {
    (
      // Sub-header (Typst 0.14+): never left alone at the bottom of a page, repeated when the
      // unit continues on the next page.
      table.header(
        level: 2,
        table.cell(colspan: 6, fill: rgb("#f3f6f4"))[*Dział #u.index: #u.title* (#u.lessons lekcji)#if u.milestone != "" { " - kończy się: " + u.milestone }],
      ),
      // Phase 22 (C3): without dates one row per topic, with its hours.
      ..for l in (if dated { d.lessons } else { d.topics }).filter(l => l.unit_index == u.index) {
        if dated {
          (
            [#l.period_index], [#l.seq], [#l.date], [#l.topic],
            [#l.objectives.join("\n")], [#if l.homework != none [#l.homework]],
          )
        } else {
          (
            [#l.number], [#l.topic], [#l.hours],
            [#l.objectives.join("\n")], [#l.requirements.join("\n")], [#l.culture_refs.join("\n")],
          )
        }
      },
    )
  },
)
