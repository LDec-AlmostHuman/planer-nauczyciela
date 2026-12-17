"""Phase 25 stage 4c (2026-12-11): szkoła podstawowa, the old text - załącznik nr 2 to the MEN
regulation of 14 February 2017 (Dz.U. 2017 poz. 356), in the wording of Dz.U. 2024 poz. 996
(D2024000099601, its załącznik nr 1), with the 2025 amendments that touch what Planer stores:

- **2025/1052** (D2025000105201) wrote wychowanie fizyczne anew - classes IV-VIII and dział IX of
  edukacja wczesnoszkolna - so those come from it.
- **2025/378** repealed wychowanie do życia w rodzinie (not built) and added an edukacja
  zdrowotna that no class follows any more: 2026/958 moved every class to the new text's
  (catalog::primary). Both amendments' other changes are aims and "Warunki" wording, not stored.

Stored under the document school type `sp_2017` (catalog::primary::OLD_TEXT): in 2026/2027 the
text of classes II, III and V-VIII, a class fewer each year until 2029/2030. The layout is liceum's
of 2018-2024 (podstawa_onecol: działy I., subsections 1., items 1)); every requirement is checked
against ISAP's HTML of 2024/996, which is the same act.

- **Class bands** as the text prints them: polski, matematyka, informatyka, mniejszości IV–VI /
  VII i VIII; historia IV / V–VIII; WF IV / V i VI / VII i VIII.
- **Język obcy nowożytny** per variant: II.1 (the first language, IV–VIII), II.2 (the second,
  VII–VIII), and their bilingual II.1.DJ / II.2.DJ, which print no list of their own - "uczeń
  spełnia wymagania określone w wariancie II.1." and a sentence of emphasis. A DJ document holds
  its base variant's requirements and, under "DJ", those paragraphs as printed.
- **Edukacja wczesnoszkolna** (classes I–III): the whole (działy I–XIII, IX from 2025/1052), and the
  areas taught as subjects of their own - IX wychowanie fizyczne, X język obcy, XI mniejszości,
  XII kaszubski, XIII etyka - each cut from the whole (`only`).
"""

from podstawa_docs import ONE, TZ, TK, WS
from podstawa_docs_sp import IV_VI, VII_VIII

OLD = dict(
    ONE,
    pdf='D2024000099601',
    school_type='sp_2017',
    also_school_types=[],
    version='2024-09',
    source_url='https://dziennikustaw.gov.pl/DU/rok/2024/pozycja/996',
    published='2024-07-05',
)
ISAP = 'DU-2024-996.html'
II_ETAP = 'II ETAP EDUKACYJNY'
TITLE = (
    'Podstawa programowa kształcenia ogólnego dla szkoły podstawowej - {name} - załącznik nr 2 do '
    'rozporządzenia MEN z 14 lutego 2017 r. (Dz.U. 2017 poz. 356 ze zm.) w brzmieniu nadanym '
    'rozporządzeniem Ministra Edukacji {act}, wymagania szczegółowe'
)
ACT_996 = 'z 28 czerwca 2024 r. (Dz.U. 2024 poz. 996)'
ACT_1052 = 'z 21 lipca 2025 r. (Dz.U. 2025 poz. 1052)'
PDF_1052 = 'D2025000105201'


def title(name, act=ACT_996):
    return TITLE.format(name=name, act=act)


def isap(start, end):
    """The subject's section of ISAP's 2024/996 text, searched after the II etap's title (the
    annex of branżowa I repeats the subject names)."""
    return (ISAP, start, end, II_ETAP)


def one(out, subject, name, pages, starts, ends=WS, isap_spec=None, **more):
    # A part's own options (podstawa_build): its misprints and a number printed twice.
    part = dict(pages=pages, starts=starts, ends=ends, **{k: more.pop(k) for k in ('misprints', 'twice') if k in more})
    return dict(OLD, out=out, parts=[part], subject=subject, title=title(name), isap=isap_spec, **more)


def later_band(out, subject, name, pages, band, first, ends=WS, isap_spec=None):
    """A later class band that opens with one sentence before its first dział - polski VII i
    VIII: "Uczeń spełnia wymagania określone dla klas IV–VI." It is a requirement, read as the
    band's own (podstawa_de) under code 0 and the band's printed heading, so it lists first."""
    parts = [
        dict(pages=pages, starts=(band,), ends=(first,), layout='de', code='0', title=band.capitalize()),
        dict(pages=pages, starts=(band, first), keep_start=True, ends=ends),
    ]
    return dict(OLD, out=out, parts=parts, subject=subject, title=title(name), isap=isap_spec)


# Język obcy nowożytny: a variant opens with "Podstawa programowa – wariant II.1." and its own
# "Treści nauczania"; the bilingual variant's paragraphs follow their base variant's list.
def variant(name):
    return f'Podstawa programowa – wariant {name}'


LANG = {
    'ii1': ((75, 80), variant('II.1.DJ'), 'wariant II.1 - nauczany jako pierwszy (klasy IV–VIII)'),
    'ii2': ((81, 86), variant('II.2.DJ'), 'wariant II.2 - nauczany jako drugi (klasy VII i VIII)'),
}
DJ = {
    'ii1dj': ('ii1', (80, 81), (variant('II.2.'),),
              'wariant II.1.DJ - nauczany jako pierwszy w oddziałach dwujęzycznych (klasy VII i VIII)'),
    'ii2dj': ('ii2', (86, 86), WS,
              'wariant II.2.DJ - nauczany jako drugi w oddziałach dwujęzycznych (klasy VII i VIII)'),
}


def language(key):
    if key in LANG:
        pages, ends, name = LANG[key]
        parts = [dict(pages=pages, starts=(variant(key.upper()[:2] + '.' + key[2] + '.'), TZ), ends=(ends,))]
    else:
        base, pages_dj, ends_dj, name = DJ[key]
        pages, ends, _ = LANG[base]
        label = f'II.{base[2]}.DJ'
        parts = [
            dict(pages=pages, starts=(variant(f'II.{base[2]}.'), TZ), ends=(ends,)),
            # The bilingual variant's own paragraphs, as printed (podstawa_de reads prose).
            dict(pages=pages_dj, starts=(variant(label), TZ), ends=ends_dj, layout='de', code='DJ',
                 title=f'Oddziały dwujęzyczne (wariant {label})'),
        ]
    return dict(
        OLD, out=f'jezyk-obcy-{key}-sp-2017.json', parts=parts, subject=f'jezyk_obcy.{key}',
        title=title(f'język obcy nowożytny, {name}'),
        isap=isap('wariant II.1.' if key.startswith('ii1') else 'wariant II.2.',
                  'wariant II.2.' if key.startswith('ii1') else 'JĘZYK ŁACIŃSKI'),
    )


# Edukacja wczesnoszkolna: its "Treści nauczania" open with a paragraph ending "a nie
# przedmiotowy."; działy I–XIII, IX in 2025/1052's wording. Read in three regions around its two
# reading lists, which Planer does not store (as polski's): dział I up to its "Propozycja
# lektur …", II–XII up to kaszubski's "Lektury:", and XIII.
EW_I = dict(pages=(29, 32), starts=(TZ, 'a nie przedmiotowy.'),
            ends=('Propozycja lektur do wspólnego i indywidualnego czytania:',))
EW_II_XII = dict(pages=(33, 53), starts=('II. Edukacja matematyczna.',), keep_start=True, ends=('Lektury:',),
                 first_dzial=2)
EW_XIII = dict(pages=(53, 54), starts=('XIII. Etyka.',), keep_start=True, ends=WS, first_dzial=13)
ROMAN = ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI', 'XII', 'XIII']
EW_IX = dict(pages=(2, 3), pdf=PDF_1052, starts=('fizyczne.” otrzymuje brzmienie:',),
             ends=('– w części zatytułowanej „Warunki i sposób realizacji” wyrazy „Proces edukacji w klasach I–III opiera się na',),
             first_dzial=9, quoted=True)
I_III = 'edukacja wczesnoszkolna, klasy I–III'
EW_ISAP = (ISAP, 'I ETAP EDUKACYJNY', II_ETAP)


def ew_whole():
    parts = [EW_I, dict(EW_II_XII, only=set(ROMAN[1:8])), EW_IX, dict(EW_II_XII, only=set(ROMAN[9:12])), EW_XIII]
    # VIII.2.5 "… hymn Polski," - the comma as printed, where the list goes on with 6).
    return dict(OLD, out='edukacja-wczesnoszkolna-sp-2017.json', parts=parts, subject='edukacja_wczesnoszkolna',
                title=title(f'{I_III} (dział IX w brzmieniu nadanym rozporządzeniem Ministra Edukacji {ACT_1052})'),
                isap=EW_ISAP, as_printed=['VIII.2.5'])


def ew_area(key, dzial, name):
    if dzial == 'IX':
        parts, act = [EW_IX], ACT_1052
    elif dzial == 'XIII':
        parts, act = [EW_XIII], ACT_996
    else:
        parts, act = [dict(EW_II_XII, only={dzial})], ACT_996
    return dict(OLD, out=f'{key.replace("_", "-").replace(".", "-")}-sp-2017.json', parts=parts, subject=key,
                title=title(f'{I_III}: {name}', act), isap=EW_ISAP)


# Wychowanie fizyczne, classes IV–VIII (2025/1052): działy with a leading question and a table of
# aims marked "X" (podstawa_dzialy, as liceum's 2025 WF); its doświadczenia edukacyjne close the
# subject and belong to every band (podstawa_de).
WF = dict(OLD, layout='dzialy', pdf=PDF_1052, version='2025-09',
          # Its X columns begin at 277 pt, as liceum's 2025 WF.
          marks_x=270.0,
          source_url='https://dziennikustaw.gov.pl/DU/rok/2025/pozycja/1052', published='2025-08-01')
WF_EXP = 'W ramach zajęć wychowania fizycznego uczniowie zdobywają unikalne doświadczenia edukacyjne, które'


def wf(band, name, pages, starts, ends):
    parts = [
        dict(pages=pages, starts=starts, ends=ends),
        dict(pages=(17, 18), starts=(WF_EXP,), keep_start=True, ends=WS, layout='de'),
    ]
    return dict(WF, out=f'wf-{band}-sp-2017.json', parts=parts, subject=f'wf.{band}',
                title=title(f'wychowanie fizyczne, {name}', ACT_1052))


# Historia, klasa IV: its list closes with optional topics - "Treści dodatkowe, nieobowiązkowe,
# do wyboru przez nauczyciela w porozumieniu z uczniami. Nauczyciel może zaproponować także inną
# tematykę, ważną dla jego uczniów." and "1. Plemiona słowiańskie." … "9. Bitwa Warszawska
# 1920 r." Stored as the new text's optional lists are: under "F", the second sentence its own
# requirement, the topics F.1-F.9.
EXTRA = 'Treści dodatkowe, nieobowiązkowe, do wyboru przez nauczyciela w porozumieniu z uczniami.'


def historia_iv():
    parts = [
        dict(pages=(105, 107), starts=(TZ, 'KLASA IV'), ends=(EXTRA,)),
        dict(pages=(106, 107), starts=(EXTRA,), ends=('KLASY V–VIII',), layout='de', code='F', title=EXTRA[:-1],
             topics=True),
    ]
    return dict(OLD, out='historia-iv-sp-2017.json', parts=parts, subject='historia.iv', title=title('historia, klasa IV'),
                isap=isap('HISTORIA', 'WIEDZA O SPOŁECZEŃSTWIE'))


DOCS = [
    one('polski-iv-vi-sp-2017.json', 'polski.iv-vi', 'język polski, klasy IV–VI', (63, 68), (TZ, 'KLASY IV–VI'),
        ('Lektury obowiązkowe (pozycje książkowe poznawane w całości):',), isap('JĘZYK POLSKI', 'JĘZYK OBCY NOWOŻYTNY')),
    later_band('polski-vii-viii-sp-2017.json', 'polski.vii-viii', 'język polski, klasy VII i VIII', (68, 72), 'KLASY VII i VIII',
               'I. Kształcenie literackie i kulturowe.', ('Lektury obowiązkowe (pozycje książkowe poznawane w całości):',),
               isap('JĘZYK POLSKI', 'JĘZYK OBCY NOWOŻYTNY')),
    *[language(k) for k in ('ii1', 'ii1dj', 'ii2', 'ii2dj')],
    one('lacinski-sp-2017.json', 'lacinski', 'język łaciński i kultura antyczna', (90, 92), (TZ,), ('Warunki realizacji',),
        isap('JĘZYK ŁACIŃSKI', 'MUZYKA'), misprints={'II.W ': 'II. W '}, twice={'I.2': 'I.2a'}),
    one('muzyka-sp-2017.json', 'muzyka', 'muzyka', (93, 98), (TZ,), isap_spec=isap('MUZYKA', 'PLASTYKA')),
    one('plastyka-sp-2017.json', 'plastyka', 'plastyka', (99, 102), (TZ,), isap_spec=isap('PLASTYKA', 'HISTORIA')),
    historia_iv(),
    one('historia-v-viii-sp-2017.json', 'historia.v-viii', 'historia, klasy V–VIII', (107, 116), ('KLASY V–VIII',),
        isap_spec=isap('HISTORIA', 'WIEDZA O SPOŁECZEŃSTWIE'), misprints={'XVIIII. ': 'XVIII. '}),
    one('wos-sp-2017.json', 'wos', 'wiedza o społeczeństwie', (118, 123), ('Treści nauczania – wymagania szczegółowe:',),
        isap_spec=isap('WIEDZA O SPOŁECZEŃSTWIE', 'PRZYRODA')),
    # VI.3 and VII.3 are printed without their ";" (page 128-129, checked on the page image).
    one('przyroda-sp-2017.json', 'przyroda', 'przyroda', (126, 129), (TK,), isap_spec=isap('PRZYRODA', 'GEOGRAFIA'),
        as_printed=['VI.3', 'VII.3']),
    one('geografia-sp-2017.json', 'geografia', 'geografia', (133, 142), (TZ,), isap_spec=isap('GEOGRAFIA', 'BIOLOGIA')),
    # III.9 has no point 5: 1)-4), 6), as printed and in ISAP's text.
    one('biologia-sp-2017.json', 'biologia', 'biologia', (148, 159), (TZ,), isap_spec=isap('BIOLOGIA', 'CHEMIA'),
        left_out=['III.9.5']),
    # II.3's nuclide symbol, A over Z before E, in the math font (page 162): written ^A_Z E, as
    # Unicode has no subscript Z.
    one('chemia-sp-2017.json', 'chemia', 'chemia', (162, 169), (TZ,), isap_spec=isap('CHEMIA', 'FIZYKA'),
        formulas={'II.3': ('ustala liczbę protonów i neutronów w jądrze atomowym oraz liczbę elektronów w atomie '
                           'na podstawie liczby atomowej i masowej; stosuje zapis ^A_Z E;', {'aze'})}),
    one('fizyka-sp-2017.json', 'fizyka', 'fizyka', (173, 180), (TZ,), isap_spec=isap('FIZYKA', 'MATEMATYKA'),
        formulas={'II.8': 'posługuje się pojęciem przyspieszenia do opisu ruchu prostoliniowego jednostajnie '
                          'przyspieszonego i jednostajnie opóźnionego; wyznacza wartość przyspieszenia wraz z jednostką; '
                          'stosuje do obliczeń związek przyspieszenia ze zmianą prędkości i czasem, w którym ta zmiana '
                          'nastąpiła (Δv = a ⋅ Δt);'}),
    # Formulas from the page images of pages 185-186, in liceum's linear notation (a fraction a/b;
    # a mixed number as printed, 7½). IV.13 is printed without its ";". XI.5 ends "… jak
    # w sytuacjach:" before two figures, which a requirement's text cannot hold.
    one('matematyka-iv-vi-sp-2017.json', 'matematyka.iv-vi', 'matematyka, klasy IV–VI', (183, 189), (TZ, 'KLASY IV–VI'),
        ('KLASY VII i VIII',), isap('MATEMATYKA', 'INFORMATYKA'), as_printed=['IV.13'], formulas={
            'V.7': 'oblicza wartości wyrażeń arytmetycznych, wymagających stosowania działań arytmetycznych na liczbach '
                   'całkowitych lub na liczbach zapisanych za pomocą ułamków zwykłych, liczb mieszanych i ułamków '
                   'dziesiętnych, także wymiernych ujemnych, z uwzględnieniem reguł dotyczących kolejności wykonywania '
                   'działań, o stopniu trudności nie większym niż w przykładzie: '
                   '−½ : 0,25 + 5,25 : 0,05 − 7½ ⋅ (2,5 − 3⅔) + 1,25.',
            'VI.3': 'rozwiązuje równania pierwszego stopnia z jedną niewiadomą występującą po jednej stronie równania '
                    '(przez zgadywanie, dopełnianie lub wykonanie działania odwrotnego), np. (x − 2)/3 = 4.',
        }),
    # Formulas from the page images of pages 189-192. III.4 and IX.2 end their examples with "?"
    # and "(Zadanie ma dwie odpowiedzi.)". XI.3's example has a figure between its sentences.
    one('matematyka-vii-viii-sp-2017.json', 'matematyka.vii-viii', 'matematyka, klasy VII i VIII', (189, 194),
        ('KLASY VII i VIII',), isap_spec=isap('MATEMATYKA', 'INFORMATYKA'), as_printed=['III.4', 'IX.2'], formulas={
            'I.5': 'odczytuje i zapisuje liczby w notacji wykładniczej a ⋅ 10ᵏ, gdy 1 ≤ a < 10, k jest liczbą całkowitą.',
            'II.3': 'porównuje wartość wyrażenia arytmetycznego zawierającego pierwiastki z daną liczbą wymierną oraz '
                    'znajduje liczby wymierne większe lub mniejsze od takiej wartości, np. znajduje liczbę całkowitą a '
                    'taką, że: a ≤ √137 < a + 1;',
            'VI.1': 'sprawdza, czy dana liczba jest rozwiązaniem równania (stopnia pierwszego, drugiego lub trzeciego) '
                    'z jedną niewiadomą, np. sprawdza, które liczby całkowite niedodatnie i większe od −8 są '
                    'rozwiązaniami równania x³/8 + x²/2 = 0;',
            'X.1': 'zaznacza na osi liczbowej zbiory liczb spełniających warunek taki jak x ≥ 1,5 lub taki jak x < −4/7;',
        }),
    one('informatyka-iv-vi-sp-2017.json', 'informatyka.iv-vi', 'informatyka, klasy IV–VI', (197, 199), (TZ, 'KLASY IV–VI'),
        ('KLASY VII i VIII',), isap('INFORMATYKA', 'TECHNIKA')),
    one('informatyka-vii-viii-sp-2017.json', 'informatyka.vii-viii', 'informatyka, klasy VII i VIII', (199, 201),
        ('KLASY VII i VIII',), isap_spec=isap('INFORMATYKA', 'TECHNIKA')),
    one('technika-sp-2017.json', 'technika', 'technika', (205, 208), (TZ,), isap_spec=isap('TECHNIKA', 'WYCHOWANIE FIZYCZNE')),
    one('edb-sp-2017.json', 'edb', 'edukacja dla bezpieczeństwa', (221, 225), (TZ,),
        isap_spec=isap('EDUKACJA DLA BEZPIECZEŃSTWA', 'WYCHOWANIE DO ŻYCIA W RODZINIE')),
    one('etyka-sp-2017.json', 'etyka', 'etyka', (233, 238), (TZ,), isap_spec=isap('ETYKA', 'JĘZYK MNIEJSZOŚCI')),
    one('jezyk-mniejszosci-iv-vi-sp-2017.json', 'jezyk_mniejszosci.iv-vi',
        'język mniejszości narodowej lub etnicznej, klasy IV–VI', (242, 244), (TZ, 'KLASY IV–VI'), ('KLASY VII i VIII',),
        isap('JĘZYK MNIEJSZOŚCI NARODOWEJ LUB ETNICZNEJ', 'JĘZYK REGIONALNY')),
    one('jezyk-mniejszosci-vii-viii-sp-2017.json', 'jezyk_mniejszosci.vii-viii',
        'język mniejszości narodowej lub etnicznej, klasy VII i VIII', (244, 246), ('KLASY VII i VIII', TZ),
        isap_spec=isap('JĘZYK MNIEJSZOŚCI NARODOWEJ LUB ETNICZNEJ', 'JĘZYK REGIONALNY')),
    # VIII.5 is printed without its ";"; the "Lektury:" list closing the subject is not stored.
    one('kaszubski-sp-2017.json', 'kaszubski', 'język regionalny – język kaszubski', (249, 252), (TK,), ('Lektury:',),
        isap_spec=isap('JĘZYK REGIONALNY - JĘZYK KASZUBSKI', 'BRANŻOWEJ SZKOŁY I STOPNIA'), as_printed=['VIII.5']),
    wf('iv', 'klasa IV', (6, 10), ('KLASA IV',), ('KLASY V i VI',)),
    wf('v-vi', 'klasy V i VI', (10, 13), ('KLASY V i VI',), ('KLASY VII i VIII',)),
    wf('vii-viii', 'klasy VII i VIII', (13, 17), ('KLASY VII i VIII',), (WF_EXP,)),
    ew_whole(),
    ew_area('wf.i-iii', 'IX', 'wychowanie fizyczne'),
    ew_area('jezyk_obcy.i-iii', 'X', 'edukacja językowa – język obcy nowożytny'),
    ew_area('jezyk_mniejszosci.i-iii', 'XI', 'edukacja językowa – język mniejszości narodowej lub etnicznej'),
    ew_area('kaszubski.i-iii', 'XII', 'edukacja językowa – język regionalny – język kaszubski'),
    ew_area('etyka.i-iii', 'XIII', 'etyka'),
]
