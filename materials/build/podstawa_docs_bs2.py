"""Phase 25 stage 3c (2026-12-11): the documents of branżowa szkoła II stopnia - 2018/467 Zał. 3 as
replaced by 2024/1019 Zał. 2 (pages 393-465 of the same PDF as liceum's), one range per subject;
its WF as rewritten by 2025/1035. Split from podstawa_docs.py, which had grown past the 600-line
limit; the fields are described there. Its ISAP text is searched after its annex's opening, as
the 2018 text repeats liceum's subject names.
"""

from podstawa_docs import AMENDED, ISAP, LO_2024, TZ, WS, WSD, variant

BS2 = dict(LO_2024, layout='one_column', school_type='bs2', also_school_types=[])
BS2_ISAP = 'wariant III.BS2.1'
BS2_TITLE = (
    'Podstawa programowa kształcenia ogólnego dla branżowej szkoły II stopnia - {name} - '
    'załącznik nr 3 do rozporządzenia MEN z 30 stycznia 2018 r. (Dz.U. 2018 poz. 467 ze zm.) '
    'w brzmieniu nadanym rozporządzeniem Ministra Edukacji z 28 czerwca 2024 r. '
    '(Dz.U. 2024 poz. 1019), wymagania szczegółowe'
)


def bs2_title(name):
    return BS2_TITLE.format(name=name)


DOCS = [
    dict(
        BS2,
        out='polski-bs2-2024.json',
        # Its opening sentence is the annex's note on what BS II builds on, not a requirement; its
        # "Lektura obowiązkowa" is not stored.
        parts=[dict(pages=(407, 412), starts=(TZ, 'i umiejętności nabytych w szkole podstawowej i branżowej szkole I stopnia.'), ends=('Lektura obowiązkowa:',) + WS)],
        isap=(ISAP, 'JĘZYK POLSKI', 'JĘZYK OBCY NOWOŻYTNY', BS2_ISAP),
        subject='polski',
        title=bs2_title('język polski'),
    ),
    dict(
        BS2,
        out='jezyk-obcy-bs21-bs2-2024.json',
        parts=[dict(pages=(414, 421), starts=(TZ,), ends=(variant('III.BS2.2', 421),))],
        isap=(ISAP, 'wariant III.BS2.1', 'wariant III.BS2.2', 'JĘZYK OBCY NOWOŻYTNY Podstawa programowa'),
        subject='jezyk_obcy.bs21',
        title=bs2_title('język obcy nowożytny, wariant III.BS2.1 - kontynuacja języka nauczanego w branżowej szkole I stopnia, wcześniej jako pierwszy w szkole podstawowej'),
    ),
    dict(
        BS2,
        out='jezyk-obcy-bs22-bs2-2024.json',
        parts=[dict(pages=(421, 427), starts=(TZ,), ends=(variant('III.BS2.0', 427),))],
        isap=(ISAP, 'wariant III.BS2.2', 'wariant III.BS2.0', 'JĘZYK OBCY NOWOŻYTNY Podstawa programowa'),
        subject='jezyk_obcy.bs22',
        title=bs2_title('język obcy nowożytny, wariant III.BS2.2 - kontynuacja języka nauczanego w branżowej szkole I stopnia, wcześniej jako drugi w szkole podstawowej'),
    ),
    dict(
        BS2,
        out='jezyk-obcy-bs20-bs2-2024.json',
        parts=[dict(pages=(427, 433), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'wariant III.BS2.0', 'Warunki i sposób realizacji', 'JĘZYK OBCY NOWOŻYTNY Podstawa programowa'),
        subject='jezyk_obcy.bs20',
        title=bs2_title('język obcy nowożytny, wariant III.BS2.0 - kontynuacja języka nauczanego od początku w klasie I branżowej szkoły I stopnia'),
    ),
    dict(
        BS2,
        out='matematyka-bs2-2024.json',
        parts=[dict(pages=(437, 441), starts=(TZ,), ends=WS)],
        # Transcribed from the page images of pages 437-439 (pdftoppm, offline), as liceum's: the
        # text layer hangs a fraction's numerator on the line before ("… jednocześnie; a" for V.2's
        # a/x, "… do 180°; sin α" for VII.2's sin α / cos α) and splits I.4's exponent "aˣ".
        formulas={
            'I.4': 'stosuje monotoniczność potęgowania, w szczególności własności: jeśli x < y oraz a > 1, '
            'to aˣ < aʸ, zaś gdy x < y i 0 < a < 1, to aˣ > aʸ;',
            'V.1': 'odczytuje i interpretuje wartości funkcji, określonych za pomocą tabel, wykresów, wzorów itp., '
            'również w sytuacjach wielokrotnego użycia tego samego źródła informacji lub kilku źródeł jednocześnie;',
            'V.2': 'wykorzystuje własności funkcji liniowej, kwadratowej i funkcji f(x) = a/x do rozwiązywania zadań, '
            'również w zastosowaniach praktycznych;',
            'VII.1': 'wykorzystuje definicję funkcji: sinus, cosinus i tangens dla kątów od 0° do 180°;',
            'VII.2': 'korzysta z wzorów sin²α + cos²α = 1, tg α = sin α / cos α;',
            'VII.3': 'stosuje twierdzenie cosinusów oraz wzór na pole trójkąta P = 1/2 ⋅ a ⋅ b ⋅ sin γ.',
            'IX.2': 'posługuje się równaniem okręgu (x − a)² + (y − b)² = r²;',
        },
        isap=(ISAP, 'MATEMATYKA', 'INFORMATYKA', BS2_ISAP),
        subject='matematyka',
        title=bs2_title('matematyka'),
    ),
    dict(
        BS2,
        out='informatyka-bs2-2024.json',
        parts=[dict(pages=(443, 446), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'INFORMATYKA', 'WYCHOWANIE FIZYCZNE', BS2_ISAP),
        subject='informatyka',
        title=bs2_title('informatyka'),
    ),
    dict(
        BS2,
        out='jezyk-mniejszosci-bs2-2024.json',
        parts=[dict(pages=(457, 460), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'JĘZYK MNIEJSZOŚCI', 'JĘZYK REGIONALNY', BS2_ISAP),
        subject='jezyk_mniejszosci',
        title=bs2_title('język mniejszości narodowej lub etnicznej'),
    ),
    dict(
        BS2,
        out='kaszubski-bs2-2024.json',
        # Its "Lista lektur" is not stored, as polski's reading lists are not.
        parts=[dict(pages=(462, 464), starts=(TZ,), ends=('Lista lektur',) + WS)],
        isap=(ISAP, 'JĘZYK REGIONALNY', 'Warunki i sposób realizacji', BS2_ISAP),
        subject='kaszubski',
        title=bs2_title('język regionalny - język kaszubski'),
    ),
    dict(
        AMENDED,
        out='wf-bs2-2025.json',
        pdf='D2025000103501',
        school_type='bs2',
        also_school_types=[],
        marks_x=270.0,
        parts=[dict(
            pages=(12, 14),
            starts=(WSD, 'oraz umożliwiać uczniom nabycie wskazanych umiejętności.'),
            ends=WS,
            block=dict(
                opens='W ramach zajęć wychowania fizycznego uczniowie zdobywają unikalne doświadczenia edukacyjne, które wspie-',
                code='D',
                title='Doświadczenia edukacyjne',
                subsections=[('D.1', None)],
                split=[
                    ('W ramach zajęć wychowania fizycznego', 'D', 'whole'),
                    ('Doświadczenia edukacyjne w ramach wychowania fizycznego mogą być', 'D.1', 'lead'),
                ],
            ),
        )],
        subject='wf',
        version='2025-09',
        source_url='https://dziennikustaw.gov.pl/DU/rok/2025/pozycja/1035',
        published='2025-07-30',
        title=(
            'Podstawa programowa kształcenia ogólnego dla branżowej szkoły II stopnia - wychowanie '
            'fizyczne - załącznik nr 3 do rozporządzenia MEN z 30 stycznia 2018 r. (Dz.U. 2018 poz. '
            '467 ze zm.) w brzmieniu nadanym rozporządzeniem Ministra Edukacji z 21 lipca 2025 r. '
            '(Dz.U. 2025 poz. 1035), wymagania szczegółowe'
        ),
    ),
]
