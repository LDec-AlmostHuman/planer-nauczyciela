"""Phase 25 B7 (2026-12-12; the user: "Yes, as its own option"): the podstawa for pupils with a
moderate or severe intellectual disability in szkoła podstawowa (Dz.U. 2026 poz. 378 Zał. 3, pp.
354-362; not touched by 2026/958) - the school type `spec_sp`. § 5: it applies from 2026/2027 to
every class at once, so unlike Zał. 2 it has no older text beside it.

Printed as edukacja wczesnoszkolna is (podstawa_ew): six areas with their requirements, then the
doświadczenia edukacyjne (podstawa_de). The act lists seven zajęcia, the seventh etyka, whose
content is "realizowane w sposób zintegrowany podczas wszystkich zajęć" - it has no list.

- **The whole of it** is the document `ksztalcenie_spec_sp`: "Całość działań edukacyjnych ma
  charakter zintegrowany".
- **Each area** is also a document of its own, for the teacher of those zajęcia. Porozumiewanie
  się (area 1) stands in all of them: its requirements "należy realizować w toku wszystkich zajęć
  prowadzonych z udziałem ucznia". The codes stay the act's (1.4, 3.2.a).
"""

from podstawa_docs import WS
from podstawa_docs_sp import SP, TZW

SPEC = dict(SP, layout='one_column', school_type='spec_sp')
PAGES = (354, 362)
OPENS = 'W szkole uczniowie zdobywają doświadczenia edukacyjne, które wspierają ich rozwój.'
TITLE = (
    'Podstawa programowa kształcenia ogólnego dla uczniów z niepełnosprawnością intelektualną '
    'w stopniu umiarkowanym lub znacznym w szkole podstawowej{area} - załącznik nr 3 do '
    'rozporządzenia Ministra Edukacji z 11 marca 2026 r. (Dz.U. 2026 poz. 378), wymagania szczegółowe'
)


def spec_doc(out, subject, name=None, area=None):
    """The whole text (with its experiences), or one area's document with porozumiewanie się."""
    areas = None if area is None else {1, area}
    parts = [dict(pages=PAGES, starts=(TZW,), ends=(OPENS,), layout='ew', areas=areas)]
    if area is None:
        parts.append(dict(pages=(362, 363), starts=(OPENS,), keep_start=True, ends=WS, layout='de'))
    return dict(SPEC, out=out, parts=parts, subject=subject, title=TITLE.format(area=f' - {name}' if name else ''))


DOCS = [
    spec_doc('ksztalcenie-spec-sp-2026.json', 'ksztalcenie_spec_sp'),
    spec_doc('porozumiewanie-sie-spec-sp-2026.json', 'porozumiewanie_sie', 'porozumiewanie się', 1),
    spec_doc('edukacja-srodowiskowa-spec-sp-2026.json', 'edukacja_srodowiskowa', 'edukacja środowiskowa', 2),
    spec_doc('edukacja-spoleczna-spec-sp-2026.json', 'edukacja_spoleczna', 'edukacja społeczna', 3),
    spec_doc('edukacja-osobista-zdrowotna-spec-sp-2026.json', 'edukacja_osobista_zdrowotna', 'edukacja osobista i zdrowotna', 4),
    spec_doc('edukacja-artystyczna-spec-sp-2026.json', 'edukacja_artystyczna', 'edukacja artystyczna', 5),
    spec_doc('wf-spec-sp-2026.json', 'wf', 'wychowanie fizyczne', 6),
]
