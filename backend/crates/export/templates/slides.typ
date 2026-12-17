// Studio presentation (PDF, 16:9). Data arrives as JSON in sys.inputs.data; strings are
// inserted as text (never evaluated as markup).
#let d = json(bytes(sys.inputs.data))
#let green = rgb("#1F4D3A")
#let amber = rgb("#C8873A")
#let mist = rgb("#EEF4F1")

#set document(
  title: d.title,
  author: d.teacher_name,
  keywords: ("AI-generated", "prezentacja", d.school_year, "licencja " + d.licence_id),
)
#set page(
  width: 33.867cm,
  height: 19.05cm,
  margin: (x: 1.5cm, top: 1.2cm, bottom: 1.9cm),
  footer: [
    #set text(size: 8pt, fill: luma(110))
    #emph(d.ai_notice) \
    #d.footer #h(1fr) #context counter(page).display("1 / 1", both: true)
  ],
)
#set text(font: "DejaVu Sans", size: 20pt, lang: "pl", fill: rgb("#1E2421"))
#set par(leading: 0.55em)

#for (i, s) in d.slides.enumerate() [
  #if i > 0 { pagebreak() }
  #block(height: 2.4cm, width: 100%)[
    #align(bottom)[#text(size: 30pt, weight: "bold", fill: green)[#s.title]]
  ]
  #v(0.15cm)
  #rect(width: 3cm, height: 0.14cm, fill: amber, stroke: none)
  #v(0.4cm)
  #let size = if s.bullets.len() > 5 { 17pt } else { 20pt }
  #let body = [
    #set text(size: size)
    #for b in s.bullets [
      #grid(columns: (0.8cm, 1fr), [•], [#b])
      #v(0.25cm)
    ]
  ]
  #if s.example != none [
    #grid(
      columns: (1.7fr, 1fr),
      column-gutter: 0.8cm,
      body,
      rect(width: 100%, fill: mist, stroke: none, inset: 0.5cm, radius: 0.15cm)[
        #text(size: 15pt, weight: "bold", fill: green)[Przykład] \
        #v(0.1cm)
        #text(size: 17pt)[#s.example]
      ],
    )
  ] else [
    #body
  ]
]
