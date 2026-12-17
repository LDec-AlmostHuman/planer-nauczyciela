"""Phase 25 stage 3d (2026-12-11): the documents of branżowa szkoła I stopnia - Dz.U. 2026 poz. 1012
Zał. 1 (Minister Edukacji, 14 lipca 2026 r.). In force from 1.09.2026 in every class: the act has
no transitional rule (§ 3), and its § 2 repeals the 2017 text for BS I. One range per subject in
D2026000101201; the fields are described in podstawa_docs.py. The 2026 act is not in ISAP's HTML,
so the build checks each document against the PDF alone.
"""

from podstawa_docs import ONE, TZ, WS, WSD, variant

BS1 = dict(
    ONE,
    pdf='D2026000101201',
    school_type='bs1',
    also_school_types=[],
    version='2026-09',
    source_url='https://dziennikustaw.gov.pl/DU/rok/2026/pozycja/1012',
    published='2026-07-29',
)
# The subjects written in działy with a leading question (as liceum's 2025-2026 amendments).
BS1_DZIALY = dict(BS1, layout='dzialy')
BS1_TITLE = (
    'Podstawa programowa kształcenia ogólnego dla branżowej szkoły I stopnia - {name} - '
    'załącznik nr 1 do rozporządzenia Ministra Edukacji z 14 lipca 2026 r. '
    '(Dz.U. 2026 poz. 1012), wymagania szczegółowe'
)


def bs1_title(name):
    return BS1_TITLE.format(name=name)


def one(out, subject, name, pages, starts=(TZ,), ends=WS, **more):
    """A subject in the classic layout: its detailed requirements from "Treści nauczania" to
    "Warunki i sposób realizacji"."""
    return dict(
        BS1,
        out=out,
        parts=[dict(pages=pages, starts=starts, ends=ends)],
        subject=subject,
        title=bs1_title(name),
        **more,
    )


DOCS = [
    # Its "Lektura obowiązkowa" is not stored, as liceum's reading lists are not.
    # Its opening note (what BS I builds on) is not a requirement.
    one(
        'polski-bs1-2026.json',
        'polski',
        'język polski',
        (23, 26),
        starts=(TZ, 'i doskonalenie wiadomości i umiejętności nabytych w szkole podstawowej.'),
        ends=('Lektura obowiązkowa:',) + WS,
    ),
    one(
        'jezyk-obcy-bs11-bs1-2026.json',
        'jezyk_obcy.bs11',
        'język obcy nowożytny, wariant III.BS1.1 - kontynuacja języka nauczanego jako pierwszy w szkole podstawowej',
        (29, 34),
        ends=(variant('III.BS1.2', 34),),
    ),
    one(
        'jezyk-obcy-bs12-bs1-2026.json',
        'jezyk_obcy.bs12',
        'język obcy nowożytny, wariant III.BS1.2 - kontynuacja języka nauczanego jako drugi w szkole podstawowej',
        (35, 40),
        ends=(variant('III.BS1.0', 40),),
    ),
    one(
        'jezyk-obcy-bs10-bs1-2026.json',
        'jezyk_obcy.bs10',
        'język obcy nowożytny, wariant III.BS1.0 - nauczany od początku w klasie I branżowej szkoły I stopnia',
        (41, 45),
    ),
    one('historia-bs1-2026.json', 'historia', 'historia', (49, 54)),
    dict(
        BS1_DZIALY,
        out='edukacja-obywatelska-bs1-2026.json',
        # Its tables' marks columns ("Cele", "Umiejętności" 1-6, "X") begin at x 300.
        marks_x=298.0,
        parts=[dict(
            pages=(56, 72),
            starts=(WSD, 'dany cel kształcenia oraz umożliwiać uczniom nabycie umiejętności.'),
            ends=WS,
            block=dict(
                opens='Wymagania szczegółowe dotyczące działań obywatelskich',
                code='D',
                heading=True,
                title='Wymagania szczegółowe dotyczące działań obywatelskich',
                subsections=[('D.1', 'Działania obywatelskie')],
                split=[
                    ('Działania obywatelskie są sposobem', 'D.1', 'title'),
                    ('Uczeń w ramach przedmiotu edukacja obywatelska', 'D.1', 'lead'),
                    ('Uczeń może podjąć za zgodą nauczyciela', 'D.1', 'whole'),
                    ('Uczeń dokumentuje podejmowane działania', 'D.1', 'whole'),
                ],
            ),
        )],
        subject='edukacja_obywatelska',
        title=bs1_title('edukacja obywatelska'),
    ),
    one('biznes-zarzadzanie-bs1-2026.json', 'biznes_zarzadzanie', 'biznes i zarządzanie', (80, 85)),
    one('geografia-bs1-2026.json', 'geografia', 'geografia', (89, 96)),
    one('biologia-bs1-2026.json', 'biologia', 'biologia', (100, 108)),
    one('chemia-bs1-2026.json', 'chemia', 'chemia', (110, 114)),
    one('fizyka-bs1-2026.json', 'fizyka', 'fizyka', (117, 122)),
    one(
        'matematyka-bs1-2026.json',
        'matematyka',
        'matematyka',
        (124, 127),
        # Transcribed from the page images of pages 125-126 (pdftoppm, offline), as liceum's: the
        # text layer doubles the math letters and hangs a fraction's numerator on the line before
        # ("… kontekście praktycznym; a" was V.11's a/x, "… 60°; sin α" VI.2's sin α / cos α).
        formulas={
            'II.1': 'stosuje wzory skróconego mnożenia na: (a + b)², (a − b)², a² − b²;',
            'III.1': 'przekształca równania i nierówności w sposób równoważny, w tym np. przekształca '
            'równoważnie równanie 5/(x + 1) = (x + 3)/(2x − 1);',
            'V.10': 'wykorzystuje własności funkcji liniowej i kwadratowej do interpretacji zagadnień '
            'geometrycznych, fizycznych itp., także osadzonych w kontekście praktycznym;',
            'V.11': 'posługuje się funkcją f(x) = a/x, w tym jej wykresem, do opisu i interpretacji zagadnień '
            'związanych z wielkościami odwrotnie proporcjonalnymi, również w zastosowaniach praktycznych;',
            'V.12': 'na podstawie wykresu funkcji y = f(x) szkicuje wykresy funkcji y = f(x − a), y = f(x) + b.',
            'VI.1': 'wykorzystuje definicje funkcji: sinus, cosinus i tangens dla kątów od 0° do 90°, '
            'w szczególności wyznacza wartości funkcji trygonometrycznych dla kątów 30°, 45°, 60°;',
            'VI.2': 'korzysta ze wzorów sin²α + cos²α = 1, tg α = sin α / cos α;',
        },
    ),
    one('informatyka-bs1-2026.json', 'informatyka', 'informatyka', (129, 131)),
    dict(
        BS1_DZIALY,
        out='wf-bs1-2026.json',
        # Its tables' marks columns begin at x 268.
        marks_x=265.0,
        parts=[dict(
            pages=(134, 143),
            starts=(WSD, 'dany cel kształcenia oraz umożliwiać uczniom nabycie wskazanych umiejętności.'),
            ends=WS,
            block=dict(
                opens='W ramach zajęć wychowania fizycznego uczniowie zdobywają unikalne doświadczenia',
                code='D',
                title='Doświadczenia edukacyjne',
                subsections=[('D.1', None), ('D.2', None)],
                split=[
                    ('W ramach zajęć wychowania fizycznego', 'D', 'whole'),
                    ('Doświadczenia edukacyjne w ramach wychowania fizycznego mogą być', 'D.1', 'lead'),
                    ('Powyższe doświadczenia edukacyjne mają na celu', 'D.2', 'lead'),
                    ('Doświadczenia edukacyjne nie stanowią elementu', 'D', 'whole'),
                ],
            ),
        )],
        subject='wf',
        title=bs1_title('wychowanie fizyczne'),
    ),
    one('edb-bs1-2026.json', 'edb', 'edukacja dla bezpieczeństwa', (146, 153)),
    dict(
        BS1_DZIALY,
        out='edukacja-zdrowotna-bs1-2026.json',
        parts=[dict(
            pages=(156, 165),
            starts=(WSD, 'oddziaływań dla dobra wspólnego.'),
            ends=WS,
            block=dict(
                opens='W ramach zajęć edukacji zdrowotnej uczniowie zdobywają doświadczenia edukacyjne, które',
                code='D',
                title='Doświadczenia edukacyjne',
                split=[
                    ('W ramach zajęć edukacji zdrowotnej', 'D', 'whole'),
                    ('Doświadczenia edukacyjne mogą dotyczyć', 'D', 'lead'),
                ],
            ),
        )],
        subject='edukacja_zdrowotna',
        title=bs1_title('edukacja zdrowotna'),
    ),
    dict(
        BS1_DZIALY,
        out='zdrowie-seksualne-bs1-2026.json',
        parts=[dict(
            pages=(168, 169),
            starts=(WSD, 'zdrowiem, płodnością, małżeństwem i rodziną.'),
            ends=WS,
        )],
        subject='zdrowie_seksualne',
        title=bs1_title('edukacja zdrowotna - zdrowie seksualne'),
    ),
    one('etyka-bs1-2026.json', 'etyka', 'etyka', (171, 174)),
    one('jezyk-mniejszosci-bs1-2026.json', 'jezyk_mniejszosci', 'język mniejszości narodowej lub etnicznej', (177, 179)),
    # Its "Lektury" are not stored, as liceum's reading lists are not.
    one('kaszubski-bs1-2026.json', 'kaszubski', 'język regionalny - język kaszubski', (181, 183), ends=('Lektury',) + WS),
    # Zał. 2: the special school preparing for work - one text for the whole school, not per
    # subject (its three areas "Taki sam, ale inny", "Aktywny społecznie", "Aktywny zawodowo").
    # Its opening paragraphs on how the content is chosen are not requirements.
    dict(
        BS1,
        out='przysposobienie-spec-pdp-2026.json',
        school_type='spec_pdp',
        parts=[dict(
            pages=(194, 197),
            starts=(TZ, 'zachowania i motywacje powinny ułatwiać im umiejętne pełnienie ról społecznych.'),
            ends=WS,
        )],
        subject='przysposobienie_pdp',
        title=(
            'Podstawa programowa kształcenia ogólnego dla szkoły specjalnej przysposabiającej do pracy - '
            'załącznik nr 2 do rozporządzenia Ministra Edukacji z 14 lipca 2026 r. (Dz.U. 2026 poz. 1012), '
            'wymagania szczegółowe'
        ),
    ),
    # Zał. 3: szkoła policealna - wychowanie fizyczne, its only subject; "Słuchacz:" for "Uczeń:".
    dict(
        BS1,
        out='wf-policealna-2026.json',
        school_type='policealna',
        # "Dział I. Rozwój fizyczny … Słuchacz:" - its działy named as the 2025-2026 texts name them.
        layout='dzialy',
        parts=[dict(pages=(203, 204), starts=(TZ,), ends=WS)],
        subject='wf',
        title=(
            'Podstawa programowa kształcenia ogólnego dla szkoły policealnej - wychowanie fizyczne - '
            'załącznik nr 3 do rozporządzenia Ministra Edukacji z 14 lipca 2026 r. (Dz.U. 2026 poz. 1012), '
            'wymagania szczegółowe'
        ),
    ),
]
