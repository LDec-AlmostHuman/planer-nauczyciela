"""Phase 25 B3 (2026-12-12): the reading lists of the podstawy, by output file (podstawa_lektury
reads them). Each list: its pages, its markers - from its first heading (`starts`, kept) to the
first line that is no longer the list (`ends`) - and its headings in printed order, each marked
`obligatory` where the act makes the list obligatory ("Lektura obowiązkowa") and not where it
offers examples or recommendations ("Przykładowe …", "zalecanych", łacina's kanon, which the
teacher "może dokonać wyboru jednego lub więcej").

`catalog`: an item that is one of Planer's catalogue readings (catalog/src/readings.rs, the
readings with drawn covers), so a lesson keeps the catalogue's code and cover. The data test
checks that the item opens with that reading's author and title.
"""
from podstawa_lektury import head as H

WS = ('Warunki i sposób realizacji',)

READINGS = {
    # 2024/1019, Zał. 1 - polski. A table of two columns (ZP | ZR, columns meet at 300 pt), then
    # one column from "Lektury uzupełniające" to the end of the subject's text.
    'polski-lo-technikum-2024.json': dict(
        parts=[
            dict(
                pages=(40, 41),
                columns=300.0,
                starts=('Lektura obowiązkowa',),
                ends=('Lektury uzupełniające',),
                skip=('ZAKRES PODSTAWOWY', 'ZAKRES ROZSZERZONY'),
                heads=[
                    H('Lektura obowiązkowa', True),
                    H('1. Utwory literackie poznawane w całości', True, 2),
                    H('2. Krótkie utwory literackie poznawane w całości i utwory literackie poznawane we fragmentach', True, 2),
                    H('3. Utwory poetyckie', True, 2),
                ],
            ),
            dict(
                pages=(41, 45),
                starts=('Lektury uzupełniające',),
                ends=WS,
                heads=[
                    H('Lektury uzupełniające'),
                    H('Przykładowe lektury uzupełniające'),
                    H('Utwory do XIX w. (w układzie chronologicznym)', level=2),
                    H('Utwory z XX w. (w układzie chronologicznym)', level=2),
                    H('Utwory z XXI w. (w układzie alfabetycznym)', level=2),
                    H('Proponowane dzieła teatralne i filmowe:'),
                    H('Teksty proponowane do samokształcenia:'),
                ],
            ),
        ],
        catalog={'L1.5': 'dziady_iii', 'L1.6': 'lalka', 'L1.8': 'wesele', 'ZR L1.3': 'kordian'},
    ),
    # 2024/1019, Zał. 1 - filozofia: after the zakres podstawowy's requirements.
    'filozofia-lo-technikum-2024.json': dict(
        parts=[dict(pages=(92, 92), starts=('Lektura obowiązkowa:',), ends=WS, heads=[H('Lektura obowiązkowa:', True)])],
    ),
    # 2024/1019, Zał. 1 - język łaciński i kultura antyczna: after the zakres rozszerzony's
    # requirements, for it alone.
    'lacinski-antyk-lo-technikum-2024.json': dict(
        parts=[
            dict(
                pages=(117, 118),
                starts=('Kanon tekstów dla zakresu rozszerzonego:',),
                ends=WS,
                prefix='ZR ',
                heads=[H('Kanon tekstów dla zakresu rozszerzonego:')],
            )
        ],
    ),
    # 2024/1019, Zał. 1 - etyka: "zalecanych".
    'etyka-lo-technikum-2024.json': dict(
        parts=[
            dict(
                pages=(377, 378),
                starts=('Lista lektur zalecanych do wykorzystania przy omawianiu wybranych zagadnień etycznych:',),
                ends=WS,
                heads=[H('Lista lektur zalecanych do wykorzystania przy omawianiu wybranych zagadnień etycznych:')],
            )
        ],
    ),
    # 2024/1019, Zał. 1 - kaszubski: "Lista lektur" without a word of obligation (the 2026 primary
    # text calls its own "wykaz tekstów polecanych do przeczytania").
    'kaszubski-lo-technikum-2024.json': dict(
        parts=[
            dict(
                pages=(391, 392),
                starts=('Lista lektur',),
                ends=WS,
                heads=[
                    H('Lista lektur'),
                    H('Proza:', level=2),
                    H('Poezja – wybór wierszy…', level=2, paragraph=True),
                    H('Dramat:', level=2),
                    H('Przekłady:…', level=2, paragraph=True),
                    H('Inne propozycje literackie inspirowane tematyką kaszubską.', level=2, paragraph=True),
                ],
            )
        ],
    ),
    # 2024/1019, Zał. 2 (branżowa II) - polski.
    'polski-bs2-2024.json': dict(
        parts=[
            dict(
                pages=(412, 413),
                starts=('Lektura obowiązkowa:',),
                ends=WS,
                heads=[
                    H('Lektura obowiązkowa:', True),
                    H('Lektura uzupełniająca do wyboru przez nauczyciela lub zaproponowana przez uczniów.', paragraph=True),
                ],
            )
        ],
        catalog={'L1.9': 'lalka', 'L1.11': 'wesele'},
    ),
    # 2024/1019, Zał. 2 - kaszubski.
    'kaszubski-bs2-2024.json': dict(
        parts=[
            dict(
                pages=(463, 465),
                starts=('Lista lektur',),
                ends=WS,
                heads=[
                    H('Lista lektur'),
                    H('Proza:', level=2),
                    H('Poezja:', level=2),
                    H('Dramat:', level=2),
                    H('Przekłady:…', level=2, paragraph=True),
                ],
            )
        ],
    ),
    # 2026/1012 (branżowa I) - polski; the PDFs of 2025-2026 break words at line ends (`soft`).
    'polski-bs1-2026.json': dict(
        parts=[
            dict(
                pages=(26, 27),
                starts=('Lektura obowiązkowa:',),
                ends=WS,
                soft=True,
                heads=[
                    H('Lektura obowiązkowa:', True),
                    H('Lektura uzupełniająca do wyboru przez nauczyciela lub zaproponowana przez uczniów.', paragraph=True),
                ],
            )
        ],
    ),
    # 2026/378, Zał. 2 - kaszubski: a list after each band's doświadczenia edukacyjne,
    # "polecanych do przeczytania".
    'kaszubski-iv-vi-sp-2026.json': dict(
        parts=[
            dict(pages=(339, 339), starts=('Lista lektur:',), ends=('W przypadku klas VII i VIII uczeń:',), soft=True,
                 heads=[H('Lista lektur:')])
        ],
    ),
    'kaszubski-vii-viii-sp-2026.json': dict(
        parts=[dict(pages=(340, 341), starts=('Lista lektur',), ends=WS, soft=True, heads=[H('Lista lektur')])],
    ),
    # 2024/996, Zał. 2 (szkoła podstawowa as before 2026/378) - kaszubski: "Lektury:" of klasy I-III
    # before etyka, and of klasy IV-VIII.
    # Added 2026-12-12 10:20 (Europe/Athens): edukacja wczesnoszkolna's own list in the old
    # text (2024/996, pp. 32-33, the end of dział I) - a "Propozycja", so not obligatory. The new
    # text (2026/378) prints none for classes I-III.
    'edukacja-wczesnoszkolna-sp-2017.json': dict(
        parts=[
            dict(
                pages=(32, 33),
                starts=('Propozycja lektur do wspólnego i indywidualnego czytania:',),
                ends=('II. Edukacja matematyczna.',),
                heads=[H('Propozycja lektur do wspólnego i indywidualnego czytania:')],
            )
        ],
    ),
    'kaszubski-i-iii-sp-2017.json': dict(
        parts=[dict(pages=(53, 53), starts=('Lektury:',), ends=('XIII. Etyka.',), heads=[H('Lektury:')])],
    ),
    'kaszubski-sp-2017.json': dict(
        parts=[dict(pages=(252, 253), starts=('Lektury:',), ends=WS, heads=[H('Lektury:')])],
    ),
}

# 2026/378, Zał. 2 - polski: no obligatory list, the examples "w klasach IV–VIII" for both bands.
SP_2026_POLSKI = dict(
    parts=[
        dict(
            pages=(91, 94),
            starts=('Przykładowe teksty do omówienia w klasach IV–VIII',),
            ends=('W ramach zajęć z języka polskiego uczniowie…',),
            soft=True,
            heads=[
                H('Przykładowe teksty do omówienia w klasach IV–VIII'),
                H('1. Teksty narracyjne i dramatyczne:', level=2),
                H('2. Antologie i wybory tekstów:', level=2),
                H('3. Teksty publicystyczne, popularnonaukowe, filozoficzne, biograficzne, literatura faktu:', level=2),
            ],
        )
    ],
)
READINGS['polski-iv-vi-sp-2026.json'] = SP_2026_POLSKI
READINGS['polski-vii-viii-sp-2026.json'] = SP_2026_POLSKI

# 2024/996, Zał. 2 - polski: each band's "Lektury obowiązkowe", and after klasy VII i VIII's the
# "Przykładowe lektury uzupełniające dla klas IV–VIII" with the rule how many a year - for both.
SP_2017_SUPPLEMENTARY = dict(
    pages=(72, 74),
    starts=('Przykładowe lektury uzupełniające dla klas IV–VIII:',),
    ends=WS,
    heads=[
        H('Przykładowe lektury uzupełniające dla klas IV–VIII:'),
        H('W każdym roku szkolnym są obowiązkowo poznawane:', paragraph=True),
    ],
)
SP_2017_OBLIGATORY = [
    H('Lektury obowiązkowe (pozycje książkowe poznawane w całości):', True),
    H('Krótkie utwory literackie poznawane w całości, utwory literackie poznawane we fragmentach i utwory poetyckie:', True),
]
READINGS['polski-iv-vi-sp-2017.json'] = dict(
    parts=[
        dict(pages=(68, 69), starts=(SP_2017_OBLIGATORY[0]['text'],), ends=('KLASY VII i VIII',), heads=SP_2017_OBLIGATORY),
        SP_2017_SUPPLEMENTARY,
    ],
    catalog={'L2.3': 'pan_tadeusz'},
)
READINGS['polski-vii-viii-sp-2017.json'] = dict(
    parts=[
        dict(pages=(72, 74), starts=(SP_2017_OBLIGATORY[0]['text'],), ends=('Przykładowe lektury uzupełniające dla klas IV–VIII:',),
             heads=SP_2017_OBLIGATORY),
        SP_2017_SUPPLEMENTARY,
    ],
    # Not L2.2, "Adam Mickiewicz, Reduta Ordona, Świtezianka, Pan Tadeusz (księgi: …)" - three works.
    catalog={'L1.6': 'balladyna'},
)
