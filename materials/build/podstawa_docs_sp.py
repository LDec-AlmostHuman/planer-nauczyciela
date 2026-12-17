"""Phase 25 stage 4a (2026-12-11): szkoła podstawowa, the new text for classes IV-VIII -
Dz.U. 2026 poz. 378 Zał. 2 (D2026000037801), as amended by 2026 poz. 958 (D2026000095801: its
EDB part replaced by kształcenie obronne, edukacja zdrowotna rewritten, zdrowie seksualne
added). Stored under the document school type `sp`; the text still in force in the other
classes is `sp_2017` (catalog::primary). The fields are described in podstawa_docs.py.

- **Działy are numbered 1., 2. …** (`numbering='arabic'`, podstawa_arabic): codes "1.3".
- **A subject split by grade band** ("Klasy IV–VI" / "Klasy VII i VIII"; WF IV / V–VI /
  VII–VIII; zdrowie seksualne per class) is a document per band, `<subject>.<band>`: each band
  numbers its działy from 1 again.
- **Język obcy nowożytny** is a document per CEFR level, `jezyk_obcy.<level>` (A1, A1+, A2,
  B1): the class's "Wariant".
- **An intro before the first dział** (what is marked as a module, how the optional
  requirements are chosen) is not a requirement: a part starts after its last line.
- Not in ISAP's HTML (only acts up to 2024): each document is checked against the PDF alone.
"""

from podstawa_docs import ONE, WS

SP = dict(
    ONE,
    pdf='D2026000037801',
    school_type='sp',
    also_school_types=[],
    version='2026-09',
    source_url='https://dziennikustaw.gov.pl/DU/rok/2026/pozycja/378',
    published='2026-03-20',
    numbering='arabic',
)
SP_DZIALY = dict(SP, layout='dzialy')
# The 2026/958 amendment's parts (kształcenie obronne, edukacja zdrowotna, zdrowie seksualne).
SP_958 = dict(
    SP_DZIALY,
    pdf='D2026000095801',
    source_url='https://dziennikustaw.gov.pl/DU/rok/2026/pozycja/958',
    published='2026-07-17',
)
TZW = 'Treści nauczania – wymagania szczegółowe dotyczące wiedzy i umiejętności'
IV_VI, VII_VIII = 'Klasy IV–VI', 'Klasy VII i VIII'
# Muzyka, plastyka, fizyka, etyka: "… wymagania do wyboru, które nauczyciel wybiera …".
CHOICE = 'wybiera do realizacji z klasą, tj. przynajmniej jedno wymaganie w ramach danego działu.'
SP_TITLE = (
    'Podstawa programowa kształcenia ogólnego dla szkoły podstawowej - {name} - załącznik nr 2 '
    'do rozporządzenia Ministra Edukacji z 11 marca 2026 r. (Dz.U. 2026 poz. 378){amended}, '
    'wymagania szczegółowe'
)
AMENDED_958 = ' w brzmieniu nadanym rozporządzeniem Ministra Edukacji z 8 lipca 2026 r. (Dz.U. 2026 poz. 958)'
ADDED_958 = ' w części dodanej rozporządzeniem Ministra Edukacji z 8 lipca 2026 r. (Dz.U. 2026 poz. 958)'


def sp_title(name, amended=''):
    return SP_TITLE.format(name=name, amended=amended)


def doc(base, out, subject, name, pages, starts, ends=None, band=None, amended='', **more):
    """One document: its requirements from `starts` to `ends` - by default to its subject's
    doświadczenia edukacyjne (EXP), which close it as a part of their own (podstawa_de), the
    lists of other class bands left out."""
    exp = EXP[subject.split('.')[0]]
    pages_e, opens, ends_e = (exp + (WS,))[:3]
    parts = [
        dict(pages=pages, starts=starts, ends=ends or (opens,)),
        dict(pages=pages_e, starts=(opens,), keep_start=True, ends=ends_e, layout='de', band=band),
    ]
    return dict(base, out=out, parts=parts, subject=subject, title=sp_title(name, amended), **more)


def sexual_health(klasa, pages, ends):
    """Zdrowie seksualne of one class (2026/958): "Klasa IV" names its heading, IV.1 … its items."""
    starts = (TZW, f'Klasa {klasa}') if klasa == 'IV' else (f'Klasa {klasa}',)
    part = dict(pages=pages, starts=starts, ends=ends, layout='de', code=klasa, title=f'Klasa {klasa}')
    return dict(
        SP_958, out=f'zdrowie-seksualne-{klasa.lower()}-sp-2026.json', parts=[part],
        subject=f'zdrowie_seksualne.{klasa.lower()}',
        title=sp_title(f'edukacja zdrowotna – zdrowie seksualne, klasa {klasa}', ADDED_958),
    )


# Each subject's doświadczenia edukacyjne: their pages and first words (to "Warunki i sposób
# realizacji").
EXP = {
    'polski': ((94, 95), 'W ramach zajęć z języka polskiego uczniowie…'),
    'jezyk_obcy': ((121, 122), 'W ramach zajęć z języka obcego nowożytnego uczniowie…'),
    'lacinski': ((129, 129), 'W ramach zajęć z języka łacińskiego uczniowie…'),
    'muzyka': ((135, 136), 'W ramach zajęć muzyki uczniowie…'),
    'plastyka': ((143, 144), 'W ramach zajęć plastyki uczniowie…'),
    'historia': ((168, 170), 'W ramach zajęć z historii uczniowie…'),
    'edukacja_obywatelska': ((176, 179), 'W ramach zajęć z edukacji obywatelskiej uczniowie…'),
    'przyroda': ((191, 192), 'Na zajęciach przyrody uczniowie…'),
    'geografia': ((201, 203), 'W ramach zajęć z geografii uczniowie…'),
    'biologia': ((215, 216), 'W ramach zajęć z biologii uczniowie…'),
    'chemia': ((227, 227), 'W ramach zajęć z chemii uczniowie…'),
    'fizyka': ((232, 233), 'W ramach zajęć z fizyki uczniowie…'),
    'matematyka': ((247, 248), 'W ramach zajęć z matematyki uczniowie…'),
    'informatyka': ((259, 260), 'W ramach zajęć z informatyki uczniowie…'),
    'zajecia_praktyczno_techniczne': ((266, 268), 'W ramach zajęć praktyczno-technicznych uczniowie…'),
    'wf': ((284, 285), 'W ramach zajęć wychowania fizycznego uczniowie…'),
    'etyka': ((318, 319), 'W ramach zajęć z etyki uczniowie…'),
    'jezyk_mniejszosci': ((330, 331), 'W ramach zajęć z języka mniejszości narodowej lub etnicznej uczniowie…'),
    # Its reading lists stand inside, after each band's list (podstawa_de skips them).
    'kaszubski': ((339, 340), 'W ramach zajęć z języka kaszubskiego uczniowie…'),
    # 2026/958's pages.
    'ksztalcenie_obronne': ((4, 4), 'W ramach zajęć kształcenie obronne uczniowie…'),
    'edukacja_zdrowotna': ((12, 13), 'W ramach zajęć edukacji zdrowotnej uczniowie…'),
}
B46, B78 = 'IV–VI', 'VII i VIII'

DOCS = [
    doc(SP_DZIALY, 'polski-iv-vi-sp-2026.json', 'polski.iv-vi', 'język polski, klasy IV–VI', (81, 86), (TZW, IV_VI), (VII_VIII,), B46),
    # Its list of "Przykładowe teksty do omówienia w klasach IV–VIII" is not stored, as liceum's
    # reading lists are not.
    doc(SP_DZIALY, 'polski-vii-viii-sp-2026.json', 'polski.vii-viii', 'język polski, klasy VII i VIII', (86, 94), (VII_VIII,), ('Przykładowe teksty do omówienia w klasach IV–VIII',), B78),
    doc(SP, 'jezyk-obcy-a1-sp-2026.json', 'jezyk_obcy.a1', 'język obcy nowożytny, poziom A1', (100, 105), (TZW, 'Poziom A1'), ('Poziom A1+',)),
    doc(SP, 'jezyk-obcy-a1p-sp-2026.json', 'jezyk_obcy.a1p', 'język obcy nowożytny, poziom A1+', (105, 110), ('Poziom A1+',), ('Poziom A2',)),
    doc(SP, 'jezyk-obcy-a2-sp-2026.json', 'jezyk_obcy.a2', 'język obcy nowożytny, poziom A2', (110, 116), ('Poziom A2',), ('Poziom B1',)),
    doc(SP, 'jezyk-obcy-b1-sp-2026.json', 'jezyk_obcy.b1', 'język obcy nowożytny, poziom B1', (116, 121), ('Poziom B1',)),
    doc(SP, 'lacinski-sp-2026.json', 'lacinski', 'język łaciński', (126, 129), (TZW,)),
    doc(SP_DZIALY, 'muzyka-sp-2026.json', 'muzyka', 'muzyka', (131, 135), (TZW, CHOICE)),
    doc(SP_DZIALY, 'plastyka-sp-2026.json', 'plastyka', 'plastyka', (139, 143), (TZW, CHOICE)),
    doc(SP, 'historia-iv-vi-sp-2026.json', 'historia.iv-vi', 'historia, klasy IV–VI', (147, 158), (TZW, IV_VI), (VII_VIII,), B46),
    doc(SP, 'historia-vii-viii-sp-2026.json', 'historia.vii-viii', 'historia, klasy VII i VIII', (158, 168), (VII_VIII,), band=B78),
    doc(SP_DZIALY, 'edukacja-obywatelska-sp-2026.json', 'edukacja_obywatelska', 'edukacja obywatelska', (172, 176), (TZW, 'wymaganie w ramach danego działu.')),
    doc(SP, 'przyroda-sp-2026.json', 'przyroda', 'przyroda', (182, 191), (TZW, 'klimatycznego.')),
    doc(SP_DZIALY, 'geografia-sp-2026.json', 'geografia', 'geografia', (195, 201), (TZW, 'tj. przynajmniej jedno wymaganie w ramach danego działu.')),
    doc(SP_DZIALY, 'biologia-sp-2026.json', 'biologia', 'biologia', (205, 215), (TZW, 'danego działu.')),
    # 3.4's nuclide symbol, A over Z before E, is an image on page 222 (the act's only one): the
    # text layer has a gap there. Written ^A_Z E as in the old text's II.3 (stage 4c fix,
    # 2026-12-11 - stage 4a had stored "na podstawie zapisu – ustala …").
    doc(SP, 'chemia-sp-2026.json', 'chemia', 'chemia', (220, 227), (TZW, 'Wybrane wymagania szczegółowe zostały oznaczone jako należące do modułu klimatycznego.'),
        formulas={'3.4': 'ustala liczbę protonów i neutronów na podstawie zapisu ^A_Z E – ustala relacje między dwoma '
                         'jądrami atomowymi (izotopów, dwóch różnych pierwiastków chemicznych);'},
        corrected=['3.4']),
    doc(SP_DZIALY, 'fizyka-sp-2026.json', 'fizyka', 'fizyka', (229, 232), (TZW, CHOICE)),
    doc(SP, 'matematyka-iv-vi-sp-2026.json', 'matematyka.iv-vi', 'matematyka, klasy IV–VI', (237, 243), (TZW, IV_VI), (VII_VIII,), B46),
    doc(SP, 'matematyka-vii-viii-sp-2026.json', 'matematyka.vii-viii', 'matematyka, klasy VII i VIII', (243, 247), (VII_VIII,), band=B78),
    doc(SP, 'informatyka-iv-vi-sp-2026.json', 'informatyka.iv-vi', 'informatyka, klasy IV–VI', (254, 256), (TZW, IV_VI), (VII_VIII,), B46),
    doc(SP, 'informatyka-vii-viii-sp-2026.json', 'informatyka.vii-viii', 'informatyka, klasy VII i VIII', (256, 259), (VII_VIII,), band=B78),
    doc(SP_DZIALY, 'zajecia-praktyczno-techniczne-sp-2026.json', 'zajecia_praktyczno_techniczne', 'zajęcia praktyczno-techniczne', (262, 266), (TZW, 'bezpieczeństwo i obrona, ekonomiczno-finansowy, klimatyczny, medialny.')),
    doc(SP_DZIALY, 'wf-iv-sp-2026.json', 'wf.iv', 'wychowanie fizyczne, klasa IV', (271, 276), (TZW, 'Klasa IV'), ('Klasy V i VI',)),
    doc(SP_DZIALY, 'wf-v-vi-sp-2026.json', 'wf.v-vi', 'wychowanie fizyczne, klasy V i VI', (276, 279), ('Klasy V i VI',), (VII_VIII,)),
    doc(SP_DZIALY, 'wf-vii-viii-sp-2026.json', 'wf.vii-viii', 'wychowanie fizyczne, klasy VII i VIII', (279, 284), (VII_VIII,)),
    doc(SP_DZIALY, 'etyka-sp-2026.json', 'etyka', 'etyka', (311, 318), (TZW, CHOICE)),
    doc(SP, 'jezyk-mniejszosci-iv-vi-sp-2026.json', 'jezyk_mniejszosci.iv-vi', 'język mniejszości narodowej lub etnicznej, klasy IV–VI', (321, 326), (TZW, IV_VI), (VII_VIII,), B46),
    doc(SP, 'jezyk-mniejszosci-vii-viii-sp-2026.json', 'jezyk_mniejszosci.vii-viii', 'język mniejszości narodowej lub etnicznej, klasy VII i VIII', (326, 330), (VII_VIII,), band=B78),
    doc(SP, 'kaszubski-iv-vi-sp-2026.json', 'kaszubski.iv-vi', 'język regionalny - język kaszubski, klasy IV–VI', (332, 335), (TZW, IV_VI), (VII_VIII,), B46),
    doc(SP, 'kaszubski-vii-viii-sp-2026.json', 'kaszubski.vii-viii', 'język regionalny - język kaszubski, klasy VII i VIII', (335, 339), (VII_VIII,), band=B78),
    # 2026/958: kształcenie obronne in place of the repealed edukacja dla bezpieczeństwa, edukacja
    # zdrowotna rewritten, zdrowie seksualne added.
    doc(SP_958, 'ksztalcenie-obronne-sp-2026.json', 'ksztalcenie_obronne', 'kształcenie obronne', (2, 4), (TZW, 'z klasą, tj. przynajmniej jedno wymaganie w ramach danego działu.'), amended=ADDED_958),
    doc(SP_958, 'edukacja-zdrowotna-iv-vi-sp-2026.json', 'edukacja_zdrowotna.iv-vi', 'edukacja zdrowotna, klasy IV–VI', (5, 9), (TZW, IV_VI), (VII_VIII,), B46, AMENDED_958),
    doc(SP_958, 'edukacja-zdrowotna-vii-viii-sp-2026.json', 'edukacja_zdrowotna.vii-viii', 'edukacja zdrowotna, klasy VII i VIII', (9, 12), (VII_VIII,), band=B78, amended=AMENDED_958),
    sexual_health('IV', (14, 14), ('Klasa V',)),
    sexual_health('V', (14, 14), ('Klasa VI',)),
    sexual_health('VI', (14, 14), ('Klasa VII',)),
    sexual_health('VII', (14, 14), ('Klasa VIII',)),
    sexual_health('VIII', (14, 14), WS),
]
