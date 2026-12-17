// Polish - Phase 21 (the pilot teacher's nine materials): names of the new kinds, their items, downloads,
// views, editors and checks. Merged into the `studio` namespace by studio.ts. NBSP written as
// the \u00a0 escape.
export const studioKinds = {
	kind_answer_key: 'Klucz odpowiedzi',
	kind_note: 'Notatka do nauki',
	kind_test: 'Sprawdzian',
	kind_exit_ticket: 'Bilet wyjścia i\u00a0powtórka',
	kind_spreadsheet: 'Arkusz kalkulacyjny',
	itemSection: 'Sekcja {n}',
	itemTestQuestion: 'Sprawdzian, grupa {name}, zadanie {n}',
	itemPrompt: 'Polecenie {n}',
	dlXlsx: 'XLSX dla uczniów',
	dlKeyXlsx: 'XLSX z\u00a0formułami',
	// The pupils' note.
	noteTerms: 'Słowniczek',
	noteRemember: 'Zapamiętaj',
	notePoints: 'Punkty (jeden w\u00a0wierszu)',
	// The test.
	testScale: 'Skala ocen',
	testScaleFrom: 'od {p}%',
	testScaleGroup: 'Grupa {name}: {points}\u00a0pkt',
	testPoints: '{n}\u00a0pkt',
	testGrade: 'Ocena',
	testFromPercent: 'Od (% punktów)',
	// The exit ticket.
	promptKind: 'Rodzaj polecenia',
	pkind_open: 'odpowiedź otwarta',
	pkind_scale: 'samoocena',
	pkind_choice: 'wybór',
	ticketPrint: 'Na stronie A4 mieszczą się {n} bilety do rozcięcia.',
	// The spreadsheet.
	sheetTasks: 'Polecenia dla uczniów (jedno w\u00a0wierszu)',
	sheetName: 'Nazwa arkusza',
	sheetNo: 'Arkusz {n}',
	sheetRows: 'Dane (wiersze, komórki oddzielone tabulatorem)',
	sheetTabHint: 'Tab wstawia przerwę między komórkami. Aby przejść dalej, naciśnij Esc, a\u00a0potem Tab. Zakres skopiowany z\u00a0Excela lub LibreOffice wklei się w\u00a0tym samym układzie.',
	sheetFormulaHint:
		'Komórki z\u00a0formułą (zaczynają się od „=”) w\u00a0pliku dla uczniów są puste i\u00a0żółte. Formuły zapisuj po angielsku, z\u00a0przecinkiem między argumentami: =SUM(B2:B5), =ROUND(C2,2).',
	// The answer key.
	keyLead:
		'Klucz powstaje z\u00a0karty pracy, przykładów, wersji dostosowanej, powtórki, kartkówki i\u00a0sprawdzianu z\u00a0tego pakietu - zmienia się razem z\u00a0nimi. Zatwierdzasz tamte materiały, klucz nie wymaga osobnego zatwierdzenia.',
	keyEmpty: 'Dodaj do pakietu kartę pracy, przykłady, wersję dostosowaną, kartkówkę albo sprawdzian - klucz zbiera ich odpowiedzi.',
	keyTask: 'Zadanie {n}',
	keyReady: 'Gotowy, gdy źródła są zatwierdzone',
	// Phase 21 (H7, the pilot teacher: "wybierz wzór"): the wzór of each material in "Nowa lekcja".
	stylesTitle: 'Wzór materiałów',
	stylesLead: 'Wybierz wzór albo opisz własnymi słowami, jak ma wyglądać materiał. Wybór zostanie zapamiętany na kolejne lekcje.',
	styleLabel: 'Wzór: {kind}',
	styleNote: 'Jak ma wyglądać?',
	styleNoteFor: 'Jak ma wyglądać: {kind}',
	styleNotePlaceholder: 'np. krótkie polecenia, bez tabel, zadania o\u00a0budżecie klasy',
	style_scenario_standard: 'standardowy',
	style_scenario_short: 'skrócony (jedna strona)',
	style_scenario_detailed: 'szczegółowy (słowa nauczyciela i\u00a0odpowiedzi uczniów)',
	style_presentation_standard: 'standardowa',
	style_presentation_short: 'krótka (5-7 slajdów)',
	style_presentation_visual: 'obrazowa (mało tekstu)',
	style_worksheet_standard: 'standardowa (części A, B, C)',
	style_worksheet_practice: 'ćwiczenia (8-12 krótkich zadań)',
	style_worksheet_levels: 'trzy poziomy, wszystko na lekcji',
	style_note_standard: 'pełna (teoria do nauki)',
	style_note_page: 'na jedną stronę',
	style_note_glossary: 'słowniczek pojęć',
	style_note_notebook: 'krótka, do zeszytu',
	style_quiz_standard: 'standardowa',
	style_quiz_closed: 'zamknięta (pytania wyboru)',
	style_quiz_open: 'otwarta (krótkie odpowiedzi)',
	style_test_standard: 'standardowy',
	style_test_closed: 'test wyboru',
	style_test_exam: 'w\u00a0stylu egzaminu (CKE)',
	// Checks.
	chk_answer_key_empty: 'Klucz odpowiedzi nie ma z\u00a0czego powstać - w\u00a0pakiecie nie ma karty pracy, kartkówki ani sprawdzianu.',
	chk_formula_function:
		'Arkusz „{sheet}”, komórka {cell}: funkcja {name} nie zadziała w\u00a0pliku XLSX - użyj angielskiej nazwy (np. SUM zamiast SUMA, IF zamiast JEŻELI).',
	chk_formula_separator:
		'Arkusz „{sheet}”, komórka {cell}: w\u00a0pliku XLSX argumenty formuły oddziela przecinek, nie średnik.',
	chk_formula_ref: 'Arkusz „{sheet}”, komórka {cell}: formuła odwołuje się do komórki poza danymi.'
};
