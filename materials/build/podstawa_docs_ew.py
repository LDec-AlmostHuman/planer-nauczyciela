"""Phase 25 stage 4b (2026-12-11): edukacja wczesnoszkolna, classes I-III of the 2026 primary
podstawa (Dz.U. 2026 poz. 378 Zał. 2, pp. 46-74; not touched by 2026/958). Its 11 areas of
"Treści nauczania" are read by podstawa_ew (area 1, part 1.1, requirement 1.1.a), its closing
doświadczenia edukacyjne by podstawa_de.

- **The whole of it** is the document `edukacja_wczesnoszkolna`: the text calls its eight
  educations, the languages included, one integrated edukacja wczesnoszkolna.
- **An area taught as a subject of its own** in classes I-III - język obcy nowożytny, język
  mniejszości, kaszubski, wychowanie fizyczne, etyka (whose area is the optional etyka
  classes) - is also a document of its own, `<subject>.i-iii`, holding only its area
  (catalog::primary picks it for a class of that subject in classes I-III).
- The intro before area 1 (which requirements are marked as modules) is not a requirement:
  the part starts after its last line, as in podstawa_docs_sp.
"""

from podstawa_docs_sp import SP, TZW, sp_title
from podstawa_docs import WS

EW = dict(SP, layout='one_column')
PAGES, PAGES_D = (46, 73), (73, 74)
STARTS = (TZW, 'ekonomiczno-finansowego, kultura oraz bezpieczeństwo i obrona.')
OPENS = 'W ramach edukacji wczesnoszkolnej uczniowie…'
I_III = 'edukacja wczesnoszkolna, klasy I–III'


def ew_doc(out, subject, name, areas=None):
    """The whole of edukacja wczesnoszkolna (`areas` None, with its experiences), or the areas of
    one subject taught on its own."""
    parts = [dict(pages=PAGES, starts=STARTS, ends=(OPENS,), layout='ew', areas=areas)]
    if areas is None:
        parts.append(dict(pages=PAGES_D, starts=(OPENS,), keep_start=True, ends=WS, layout='de'))
    return dict(EW, out=out, parts=parts, subject=subject, title=sp_title(name))


DOCS = [
    ew_doc('edukacja-wczesnoszkolna-sp-2026.json', 'edukacja_wczesnoszkolna', I_III),
    ew_doc('jezyk-obcy-i-iii-sp-2026.json', 'jezyk_obcy.i-iii', f'{I_III}: edukacja językowa – język obcy nowożytny', {2}),
    ew_doc('jezyk-mniejszosci-i-iii-sp-2026.json', 'jezyk_mniejszosci.i-iii',
           f'{I_III}: edukacja językowa – język mniejszości narodowej lub etnicznej', {3}),
    ew_doc('kaszubski-i-iii-sp-2026.json', 'kaszubski.i-iii', f'{I_III}: edukacja językowa – język regionalny – język kaszubski', {4}),
    ew_doc('wf-i-iii-sp-2026.json', 'wf.i-iii', f'{I_III}: wychowanie fizyczne', {10}),
    ew_doc('etyka-i-iii-sp-2026.json', 'etyka.i-iii', f'{I_III}: etyka', {11}),
]
