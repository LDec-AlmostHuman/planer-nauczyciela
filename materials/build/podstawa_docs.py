"""Phase 25 (2026-12-11): the core-curriculum documents built from the official PDFs - one entry
per output file in data/podstawa/. Sources and which act applies where:
docs/support/podstawa-programowa-zrodla.md. Built by podstawa_build.py.

Fields:
  out            file name in data/podstawa/
  pdf            the downloaded Dziennik Ustaw PDF (materials/podstawa-zrodla/<pdf>.pdf)
  pages          first and last page of the subject in that PDF
  layout         'two_columns' (ZAKRES PODSTAWOWY | ZAKRES ROZSZERZONY table)
  boundary       x (pt) between the two table columns
  starts, ends   line texts that open / close the detailed requirements
  isap           ISAP HTML to compare with (unchanged requirements must match it exactly), and
                 the section of it to search: (file, from text, to text)
  subject, school_type, also_school_types, version, title, source_url, published
                 the JSON fields (see domain::plan::curriculum::CurriculumFile)
  optional_notes footnote marks that make a requirement optional ("5)" - Phase 25 B2, 2026-12-12:
                 fizyka's "Wymaganie fakultatywne"); a requirement under an optional heading
                 (`X.F`) is marked without it
"""

LO_2024 = dict(
    pdf='D2024000101901',
    layout='two_columns',
    boundary=316.0,
    starts=('Treści nauczania – wymagania szczegółowe', 'ZAKRES PODSTAWOWY'),
    school_type='lo',
    # 2018/467 § 1 pkt 1: one podstawa for every liceum ogólnokształcące (also for adults) and
    # technikum.
    also_school_types=['lo_dor', 'technikum'],
    version='2024-09',
    source_url='https://dziennikustaw.gov.pl/DU/rok/2024/pozycja/1019',
    published='2024-07-10',
)

LO_TITLE = (
    'Podstawa programowa kształcenia ogólnego dla liceum ogólnokształcącego i technikum - {name} '
    '({scope}) - załącznik nr 1 do rozporządzenia MEN z 30 stycznia 2018 r. '
    '(Dz.U. 2018 poz. 467 ze zm.) w brzmieniu nadanym rozporządzeniem Ministra Edukacji '
    'z 28 czerwca 2024 r. (Dz.U. 2024 poz. 1019), wymagania szczegółowe'
)


def lo_title(name, scope='zakres podstawowy i rozszerzony'):
    return LO_TITLE.format(name=name, scope=scope)

# One column (2026-12-11): the sciences, informatyka - a part per range printed on its own
# (`prefix` 'ZR '), or both ranges inside each dział (informatyka, matematyka).
TZ = 'Treści nauczania – wymagania szczegółowe'
WS = ('Warunki i sposób realizacji',)
ONE = dict(LO_2024, layout='one_column')
# "Treści nauczania – wymagania szczegółowe obejmują wymagania określone dla zakresu podstawowego
# oraz poniższe wymagania": the zakres rozszerzony adds to the basic one (geografia, biznes).
ZR_ADDS = (TZ, 'podstawowego oraz poniższe wymagania.')
ISAP = 'DU-2018-467.html'
# "Treści kształcenia – wymagania szczegółowe": the arts subjects' heading (muzyka, historia
# muzyki, historia sztuki).
TK = 'Treści kształcenia – wymagania szczegółowe'
ZP, ZR = 'zakres podstawowy', 'zakres rozszerzony'

# The subjects the 2025-2026 amendments wrote anew (stage 3): one column, działy with a leading
# question (podstawa_dzialy); their detailed requirements follow an intro, so a part starts after
# the intro's last line.
AMENDED = dict(ONE, layout='dzialy')
WSD = 'Wymagania szczegółowe dotyczące wiedzy i umiejętności'
AMENDED_TITLE = (
    'Podstawa programowa kształcenia ogólnego dla liceum ogólnokształcącego i technikum - {name} '
    '(zakres podstawowy) - załącznik nr 1 do rozporządzenia MEN z 30 stycznia 2018 r. '
    '(Dz.U. 2018 poz. 467 ze zm.) w brzmieniu nadanym rozporządzeniem Ministra Edukacji {act}, '
    'wymagania szczegółowe'
)


def amended_title(name, act):
    return AMENDED_TITLE.format(name=name, act=act)


# Stage 3b (2026-12-11): a subject whose podstawa has official variants gets one document per
# variant, its subject key `<subject>.<variant>` (catalog::podstawa_subject maps a class to it).
LANG_TITLE = (
    'Podstawa programowa kształcenia ogólnego dla liceum ogólnokształcącego i technikum - język obcy '
    'nowożytny, {variant} - załącznik nr 1 do rozporządzenia MEN z 30 stycznia 2018 r. '
    '(Dz.U. 2018 poz. 467 ze zm.) w brzmieniu nadanym rozporządzeniem Ministra Edukacji '
    'z 28 czerwca 2024 r. (Dz.U. 2024 poz. 1019), wymagania szczegółowe'
)


def variant(name, page):
    """A language variant's opening line ("Podstawa programowa – wariant III.1.R") - where the
    one before it ends."""
    return f'Podstawa programowa – wariant {name}'


DOCS = [
    dict(
        LO_2024,
        out='polski-lo-technikum-2024.json',
        pages=(30, 48),
        ends=('Lektura obowiązkowa',),
        isap=('DU-2018-467.html', 'JĘZYK POLSKI ZAKRES PODSTAWOWY I ROZSZERZONY', 'JĘZYK OBCY NOWOŻYTNY'),
        subject='polski',
        title=lo_title('język polski'),
    ),
    dict(
        LO_2024,
        out='historia-lo-technikum-2024.json',
        pages=(148, 170),
        # The left column ends by x 290, the right starts at 296.
        boundary=293.0,
        ends=('Warunki i sposób realizacji',),
        isap=('DU-2018-467.html', 'HISTORIA ZAKRES PODSTAWOWY I ROZSZERZONY', 'WIEDZA O SPOŁECZEŃSTWIE'),
        subject='historia',
        title=lo_title('historia'),
    ),
    dict(
        ONE,
        out='informatyka-lo-technikum-2024.json',
        parts=[dict(pages=(342, 348), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'INFORMATYKA ZAKRES PODSTAWOWY I ROZSZERZONY', 'WYCHOWANIE FIZYCZNE ZAKRES PODSTAWOWY'),
        subject='informatyka',
        title=lo_title('informatyka'),
    ),
    dict(
        ONE,
        out='matematyka-lo-technikum-2024.json',
        parts=[dict(pages=(327, 335), starts=(TZ,), ends=WS)],
        # The requirements with a formula in the math font (2026-12-11), transcribed from the page
        # images of pages 328-333 (pdftoppm, offline): the text layer doubles every math letter,
        # maps some to the wrong one ("ax + by" -> "aa + bb") and scatters stacked fractions over
        # the lines around. Linear notation: a fraction a/b, (x + 1)/(x + 2); the symbol of
        # Newton "(n nad k)", as it is read; a system of equations {…; …}. ZR V.1 is the parsed
        # text, checked and approved. The build checks that the prose is the PDF's, word for word.
        formulas={
            'ZR II.4': 'stosuje podstawowe własności trójkąta Pascala oraz następujące własności współczynnika '
            'dwumianowego (symbolu Newtona): (n nad 0) = 1, (n nad 1) = n, (n nad n−1) = n, (n nad k) = (n nad n−k), '
            '(n nad k) + (n nad k+1) = (n+1 nad k+1);',
            'ZR II.5': 'korzysta ze wzorów na: a³ + b³, a³ − b³, aⁿ − bⁿ, (a + b)ⁿ i (a − b)ⁿ;',
            'ZR II.6': 'dodaje i odejmuje wyrażenia wymierne, np.: 1/(x + 1) − 1/x, 1/x + 1/x² + 1/x³, '
            '(x + 1)/(x + 2) + (x − 1)/(x + 1).',
            'III.1': 'przekształca równania i nierówności w sposób równoważny, w tym np. przekształca równoważnie '
            'równanie 5/(x + 1) = (x + 3)/(2x − 1);',
            'ZR III.7': 'rozwiązuje równania wymierne postaci V(x)/W(x) = 0, gdzie wielomiany V(x) i W(x) są zapisane '
            'w postaci iloczynowej.',
            'ZR IV': 'rozwiązuje układy równań liniowych i kwadratowych z dwiema niewiadomymi, które można sprowadzić '
            'do równania kwadratowego lub liniowego, a które nie są trudniejsze niż '
            '{x² + y² + ax + by = c; x² + y² + dx + ey = f}.',
            'V.12': 'na podstawie wykresu funkcji y = f(x) szkicuje wykresy funkcji y = f(x − a), y = f(x) + b;',
            'V.13': 'posługuje się funkcją f(x) = a/x, w tym jej wykresem, do opisu i interpretacji zagadnień związanych '
            'z wielkościami odwrotnie proporcjonalnymi, również w zastosowaniach praktycznych;',
            'ZR V.1': 'na podstawie wykresu funkcji y = f(x) rysuje wykresy funkcji y = −f(x), y = f(−x);',
            'ZR V.3': 'dowodzi monotoniczności funkcji zadanej wzorem, jak w przykładzie: wykaż, że funkcja '
            'f(x) = (x − 1)/(x + 2) jest monotoniczna w przedziale (−∞, −2).',
            'ZR VI.1': 'oblicza granice ciągów, korzystając z granic ciągów typu 1/n, ⁿ√a oraz twierdzeń o granicach '
            'sumy, różnicy, iloczynu i ilorazu ciągów zbieżnych, a także twierdzenia o trzech ciągach;',
            'VII.1': 'wykorzystuje definicje funkcji: sinus, cosinus i tangens dla kątów od 0° do 180°, w szczególności '
            'wyznacza wartości funkcji trygonometrycznych dla kątów 30°, 45°, 60°;',
            'VII.2': 'korzysta z wzorów sin²α + cos²α = 1, tg α = sin α / cos α;',
            'VII.3': 'stosuje twierdzenie cosinusów oraz wzór na pole trójkąta P = 1/2 ⋅ a ⋅ b ⋅ sin γ;',
            'IX.4': 'posługuje się równaniem okręgu (x − a)² + (y − b)² = r²;',
        },
        # The "1" of ZR VI.1's 1/n, set above its line.
        strays=['p331 line outside an item: 1'],
        isap=(ISAP, 'MATEMATYKA ZAKRES PODSTAWOWY I ROZSZERZONY', 'INFORMATYKA ZAKRES PODSTAWOWY I ROZSZERZONY'),
        subject='matematyka',
        title=lo_title('matematyka'),
    ),
    dict(
        ONE,
        out='geografia-lo-technikum-2024.json',
        parts=[
            dict(pages=(183, 192), starts=(TZ,), ends=('ZAKRES ROZSZERZONY',)),
            dict(pages=(193, 204), starts=ZR_ADDS, ends=WS, prefix='ZR '),
        ],
        isap=(ISAP, 'GEOGRAFIA ZAKRES PODSTAWOWY', 'BIOLOGIA ZAKRES PODSTAWOWY'),
        subject='geografia',
        title=lo_title('geografia'),
    ),
    dict(
        ONE,
        out='biznes-zarzadzanie-lo-technikum-2024.json',
        # New in 2023 (2023/1708 via 2024/1019): not in ISAP's 2018 text.
        parts=[
            dict(pages=(216, 221), starts=(TZ,), ends=('ZAKRES ROZSZERZONY',)),
            dict(pages=(223, 231), starts=ZR_ADDS, ends=WS, prefix='ZR '),
        ],
        subject='biznes_zarzadzanie',
        title=lo_title('biznes i zarządzanie'),
    ),
    dict(
        ONE,
        out='biologia-lo-technikum-2024.json',
        parts=[
            dict(pages=(237, 246), starts=(TZ,), ends=WS),
            dict(pages=(249, 268), starts=(TZ,), ends=WS, prefix='ZR '),
        ],
        # The zakres rozszerzony restates the basic one in full: an extended class follows it alone.
        extended_standalone=True,
        isap=(ISAP, 'BIOLOGIA ZAKRES PODSTAWOWY', 'CHEMIA ZAKRES PODSTAWOWY'),
        subject='biologia',
        title=lo_title('biologia'),
    ),
    dict(
        ONE,
        out='chemia-lo-technikum-2024.json',
        parts=[
            dict(pages=(271, 281), starts=(TZ,), ends=WS),
            dict(pages=(285, 299), starts=(TZ,), ends=WS, prefix='ZR '),
        ],
        extended_standalone=True,
        isap=(ISAP, 'CHEMIA ZAKRES PODSTAWOWY', 'FIZYKA ZAKRES PODSTAWOWY'),
        subject='chemia',
        title=lo_title('chemia'),
    ),
    dict(
        ONE,
        out='fizyka-lo-technikum-2024.json',
        parts=[
            dict(pages=(303, 309), starts=(TZ,), ends=WS),
            dict(pages=(312, 323), starts=(TZ,), ends=WS, prefix='ZR '),
        ],
        extended_standalone=True,
        # Phase 25 B2: footnotes 5) (zakres podstawowy) and 6) (rozszerzony, "… Z takiego
        # wymagania nie jest przeprowadzany egzamin maturalny") read "Wymaganie fakultatywne".
        optional_notes=('5)', '6)'),
        isap=(ISAP, 'FIZYKA ZAKRES PODSTAWOWY', 'MATEMATYKA ZAKRES PODSTAWOWY I ROZSZERZONY'),
        subject='fizyka',
        title=lo_title('fizyka'),
    ),
    # Phase 25 stage 3 (2026-12-11): the subjects with one range. A subject with zakres
    # rozszerzony only (WOS, historia sztuki, historia tańca) keeps plain codes: its one list is
    # the whole of what any class of it covers.
    dict(
        ONE,
        out='plastyka-lo-technikum-2024.json',
        parts=[dict(pages=(134, 136), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'PLASTYKA ZAKRES PODSTAWOWY', 'HISTORIA SZTUKI ZAKRES ROZSZERZONY'),
        subject='plastyka',
        title=lo_title('plastyka', ZP),
    ),
    dict(
        ONE,
        out='historia-sztuki-lo-technikum-2024.json',
        parts=[dict(pages=(139, 144), starts=(TK,), ends=WS)],
        isap=(ISAP, 'HISTORIA SZTUKI ZAKRES ROZSZERZONY', 'HISTORIA ZAKRES PODSTAWOWY I ROZSZERZONY'),
        subject='historia_sztuki',
        title=lo_title('historia sztuki', ZR),
    ),
    dict(
        ONE,
        out='historia-tanca-lo-technikum-2024.json',
        parts=[dict(pages=(127, 133), starts=(TZ,), ends=WS)],
        subject='historia_tanca',
        title=lo_title('historia tańca', ZR),
    ),
    dict(
        ONE,
        out='wos-lo-technikum-2024.json',
        parts=[dict(pages=(171, 181), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'WIEDZA O SPOŁECZEŃSTWIE ZAKRES PODSTAWOWY', 'GEOGRAFIA ZAKRES PODSTAWOWY'),
        subject='wos',
        title=lo_title('wiedza o społeczeństwie', ZR),
    ),
    dict(
        ONE,
        out='edb-lo-technikum-2024.json',
        parts=[dict(pages=(358, 365), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'EDUKACJA DLA BEZPIECZEŃSTWA ZAKRES PODSTAWOWY', 'WYCHOWANIE DO ŻYCIA W RODZINIE ZAKRES PODSTAWOWY'),
        subject='edb',
        title=lo_title('edukacja dla bezpieczeństwa', ZP),
    ),
    dict(
        ONE,
        out='etyka-lo-technikum-2024.json',
        # The recommended reading after II.6 is not stored, as polski's reading lists are not.
        parts=[dict(pages=(372, 377), starts=(TZ,), ends=('Lista lektur zalecanych do wykorzystania przy omawianiu wybranych zagadnień etycznych:',) + WS)],
        isap=(ISAP, 'ETYKA ZAKRES PODSTAWOWY', 'JĘZYK MNIEJSZOŚCI NARODOWEJ LUB ETNICZNEJ ZAKRES PODSTAWOWY I ROZSZERZONY'),
        subject='etyka',
        title=lo_title('etyka', ZP),
    ),
    # Stage 3b (2026-12-11): the minority and regional languages, a ZP | ZR table as polski's.
    dict(
        LO_2024,
        out='jezyk-mniejszosci-lo-technikum-2024.json',
        # Its table's right column starts at x 299, polski's at 337.
        boundary=292.0,
        pages=(380, 385),
        ends=WS,
        isap=(ISAP, 'JĘZYK MNIEJSZOŚCI NARODOWEJ LUB ETNICZNEJ ZAKRES PODSTAWOWY I ROZSZERZONY', 'JĘZYK REGIONALNY'),
        subject='jezyk_mniejszosci',
        title=lo_title('język mniejszości narodowej lub etnicznej'),
    ),
    dict(
        LO_2024,
        out='kaszubski-lo-technikum-2024.json',
        boundary=292.0,
        pages=(388, 392),
        # Its "Lista lektur" after IV.2 is not stored, as polski's reading lists are not.
        ends=('Lista lektur',) + WS,
        isap=(ISAP, 'JĘZYK REGIONALNY - JĘZYK KASZUBSKI ZAKRES PODSTAWOWY I ROZSZERZONY', 'Warunki i sposób realizacji'),
        subject='kaszubski',
        title=lo_title('język regionalny - język kaszubski'),
    ),
    # Język łaciński (2024/1019, new since 2018): two official variants, one document each.
    dict(
        ONE,
        out='lacinski-od-podstaw-lo-technikum-2024.json',
        parts=[dict(pages=(80, 84), starts=(TZ,), ends=('Wariant – kontynuacja ze szkoły podstawowej',))],
        subject='lacinski.od_podstaw',
        title=lo_title('język łaciński, wariant - nauka języka od podstaw', ZP),
    ),
    dict(
        ONE,
        out='lacinski-kontynuacja-lo-technikum-2024.json',
        parts=[dict(pages=(84, 88), starts=('Wariant – kontynuacja ze szkoły podstawowej', TZ), ends=WS)],
        subject='lacinski.kontynuacja',
        title=lo_title('język łaciński, wariant - kontynuacja ze szkoły podstawowej', ZP),
    ),
    dict(
        ONE,
        out='jezyk-obcy-iii1-lo-technikum-2024.json',
        parts=[
            dict(pages=(48, 54), starts=(TZ,), ends=(variant('III.1.R', 54),)),
            # III.1.R restates every requirement at its own level: it stands alone.
            dict(pages=(54, 61), starts=(TZ,), ends=(variant('III.DJ', 61),), prefix='ZR '),
        ],
        extended_standalone=True,
        isap=(ISAP, 'wariant III.1.P', 'wariant III.DJ'),
        subject='jezyk_obcy.iii1',
        title=LANG_TITLE.format(variant='warianty III.1.P (zakres podstawowy) i III.1.R (zakres rozszerzony) - kontynuacja 1. języka obcego nowożytnego ze szkoły podstawowej'),
    ),
    dict(
        ONE,
        out='jezyk-obcy-iiidj-lo-technikum-2024.json',
        parts=[dict(pages=(61, 66), starts=(TZ,), ends=(variant('III.2.0.', 66),))],
        isap=(ISAP, 'wariant III.DJ', 'wariant III.2.0'),
        subject='jezyk_obcy.iiidj',
        title=LANG_TITLE.format(variant='wariant III.DJ - nauczany jako pierwszy albo drugi od początku w klasie I liceum ogólnokształcącego dwujęzycznego, technikum dwujęzycznego, oddziale dwujęzycznym'),
    ),
    dict(
        ONE,
        out='jezyk-obcy-iii20-lo-technikum-2024.json',
        parts=[dict(pages=(66, 71), starts=(TZ,), ends=(variant('III.2.', 71),))],
        isap=(ISAP, 'wariant III.2.0', 'wariant III.2. '),
        subject='jezyk_obcy.iii20',
        title=LANG_TITLE.format(variant='wariant III.2.0 - 2. język obcy nowożytny od początku w klasie I'),
    ),
    dict(
        ONE,
        out='jezyk-obcy-iii2-lo-technikum-2024.json',
        parts=[dict(pages=(71, 77), starts=(TZ,), ends=WS)],
        isap=(ISAP, 'wariant III.2. ', 'Warunki i sposób realizacji'),
        subject='jezyk_obcy.iii2',
        title=LANG_TITLE.format(variant='wariant III.2 - kontynuacja 2. języka obcego nowożytnego ze szkoły podstawowej'),
    ),
    dict(
        ONE,
        out='filozofia-lo-technikum-2024.json',
        parts=[
            # Its "Lektura obowiązkowa" after X.3 is not stored, as polski's reading lists are not.
            dict(pages=(89, 92), starts=(TZ,), ends=('Lektura obowiązkowa:',) + WS),
            dict(pages=(93, 100), starts=(TZ,), ends=WS, prefix='ZR '),
        ],
        isap=(ISAP, 'FILOZOFIA ZAKRES PODSTAWOWY', 'JĘZYK ŁACIŃSKI I KULTURA ANTYCZNA ZAKRES ROZSZERZONY'),
        subject='filozofia',
        title=lo_title('filozofia'),
    ),
    dict(
        ONE,
        out='lacinski-antyk-lo-technikum-2024.json',
        parts=[
            dict(pages=(101, 108), starts=(TZ,), ends=('ZAKRES ROZSZERZONY',)),
            # Its "Kanon tekstów" after III.3 is not stored, as polski's reading lists are not.
            dict(pages=(108, 118), starts=(TZ,), ends=('Kanon tekstów dla zakresu rozszerzonego:',) + WS, prefix='ZR '),
        ],
        # Its zakres rozszerzony restates the grammar of the basic one in full and never refers to
        # it (filozofia's does: "opanowuje wszystkie treści … w zakresie podstawowym").
        extended_standalone=True,
        isap=(ISAP, 'JĘZYK ŁACIŃSKI I KULTURA ANTYCZNA ZAKRES ROZSZERZONY', 'MUZYKA ZAKRES PODSTAWOWY'),
        subject='lacinski_antyk',
        title=lo_title('język łaciński i kultura antyczna'),
    ),
    dict(
        ONE,
        out='muzyka-lo-technikum-2024.json',
        parts=[dict(pages=(119, 121), starts=(TK,), ends=WS)],
        isap=(ISAP, 'MUZYKA ZAKRES PODSTAWOWY', 'HISTORIA MUZYKI ZAKRES ROZSZERZONY'),
        subject='muzyka',
        title=lo_title('muzyka', ZP),
    ),
    dict(
        ONE,
        out='historia-muzyki-lo-technikum-2024.json',
        parts=[dict(pages=(123, 127), starts=(TK,), ends=WS)],
        isap=(ISAP, 'HISTORIA MUZYKI ZAKRES ROZSZERZONY', 'PLASTYKA ZAKRES PODSTAWOWY'),
        subject='historia_muzyki',
        title=lo_title('historia muzyki', ZR),
    ),
]
