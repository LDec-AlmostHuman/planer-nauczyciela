"""Phase 25 stage 3 (2026-12-11): the liceum and technikum subjects the 2025-2026 amendments wrote
anew (edukacja obywatelska, wychowanie fizyczne, edukacja zdrowotna, zdrowie seksualne), read by
podstawa_dzialy. Split from podstawa_docs.py on 2026-12-12 (Phase 25 B2), when fizyka's optional
footnotes took it past the 500-line limit; the fields are described there.
"""

from podstawa_docs import AMENDED, WS, WSD, amended_title

DOCS = [
    # Phase 25 stage 3 (2026-12-11): the subjects the 2025-2026 amendments wrote anew - read by
    # podstawa_dzialy. Each text applies from its act's date: wychowanie fizyczne to every class
    # from 1.09.2025, edukacja obywatelska from 2025/2026 by cohort (2025/382 § 2 ust. 2),
    # edukacja zdrowotna and zdrowie seksualne in classes I-III from 2026/2027 (2026/947 § 2).
    dict(
        AMENDED,
        out='edukacja-obywatelska-lo-technikum-2025.json',
        pdf='D2025000038201',
        # The table's X columns begin at 317 pt.
        marks_x=310.0,
        parts=[dict(
            pages=(3, 13),
            # After the intro on the działy and the table's X marks.
            starts=(WSD, 'umożliwiać uczniom nabycie umiejętności.'),
            ends=WS,
            block=dict(
                opens='Wymagania szczegółowe dotyczące działań obywatelskich i projektu obywatelskiego',
                heading=True,
                code='D',
                title='Wymagania szczegółowe dotyczące działań obywatelskich i projektu obywatelskiego',
                # D.1 takes its paragraph's opening sentence as title; D.2 is named with the
                # heading's own words.
                subsections=[('D.1', 'Działania obywatelskie'), ('D.2', 'Projekt obywatelski')],
                split=[
                    ('Działania obywatelskie są sposobem', 'D.1', 'title'),
                    ('Uczeń w ramach przedmiotu edukacja obywatelska', 'D.1', 'lead'),
                    ('Uczeń może podjąć za zgodą nauczyciela', 'D.1', 'whole'),
                    ('Ponadto wszyscy uczniowie', 'D.2', 'whole'),
                    ('Podczas pracy zespołowej nad realizacją projektu', 'D.2', 'lead'),
                ],
            ),
        )],
        subject='edukacja_obywatelska',
        version='2025-09',
        source_url='https://dziennikustaw.gov.pl/DU/rok/2025/pozycja/382',
        published='2025-03-26',
        title=amended_title('edukacja obywatelska', 'z 6 marca 2025 r. (Dz.U. 2025 poz. 382)'),
    ),
    dict(
        AMENDED,
        out='wf-lo-technikum-2025.json',
        pdf='D2025000103501',
        # Its X columns begin at 277.6 pt.
        marks_x=270.0,
        parts=[dict(
            pages=(3, 8),
            starts=(WSD, 'oraz umożliwiać uczniom nabycie wskazanych umiejętności.'),
            ends=WS,
            # The educational experiences after dział IX: two lists, each named by its lead-in.
            block=dict(
                opens='W ramach zajęć wychowania fizycznego uczniowie zdobywają unikalne doświadczenia edukacyjne, które wspie-',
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
        version='2025-09',
        source_url='https://dziennikustaw.gov.pl/DU/rok/2025/pozycja/1035',
        published='2025-07-30',
        title=amended_title('wychowanie fizyczne', 'z 21 lipca 2025 r. (Dz.U. 2025 poz. 1035)'),
    ),
    dict(
        AMENDED,
        out='edukacja-zdrowotna-lo-technikum-2026.json',
        pdf='D2026000094701',
        parts=[dict(
            pages=(3, 8),
            starts=(WSD, 'wspólnego.'),
            ends=WS,
            # The educational experiences after dział IX: no heading of their own - named with
            # the paragraph's own words.
            block=dict(
                opens='W ramach zajęć edukacji zdrowotnej uczniowie zdobywają doświadczenia edukacyjne, które wspierają ich rozwój',
                code='D',
                title='Doświadczenia edukacyjne',
                split=[
                    ('W ramach zajęć edukacji zdrowotnej', 'D', 'whole'),
                    ('Doświadczenia edukacyjne mogą dotyczyć', 'D', 'lead'),
                ],
            ),
        )],
        subject='edukacja_zdrowotna',
        version='2026-09',
        source_url='https://dziennikustaw.gov.pl/DU/rok/2026/pozycja/947',
        published='2026-07-15',
        title=amended_title('edukacja zdrowotna', 'z 8 lipca 2026 r. (Dz.U. 2026 poz. 947)'),
    ),
    dict(
        AMENDED,
        out='zdrowie-seksualne-lo-technikum-2026.json',
        pdf='D2026000094701',
        parts=[dict(
            pages=(9, 10),
            starts=(WSD, 'złożonych zagadnień związanych z relacjami, zdrowiem, płodnością, małżeństwem i rodziną.'),
            ends=WS,
        )],
        subject='zdrowie_seksualne',
        version='2026-09',
        source_url='https://dziennikustaw.gov.pl/DU/rok/2026/pozycja/947',
        published='2026-07-15',
        title=amended_title('edukacja zdrowotna - zdrowie seksualne', 'z 8 lipca 2026 r. (Dz.U. 2026 poz. 947)'),
    ),
]
