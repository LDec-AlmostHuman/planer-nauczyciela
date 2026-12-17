// Polish - Phase 22 (the pilot teacher's prototype, its "Pakiet lekcji"): the examples with a
// case study, the adapted version, the full study note, the worksheet's parts A/B/C with minutes
// and points, the review on the exit ticket, and their checks. Merged into the `studio`
// namespace by studio.ts. NBSP written as the \u00a0 escape.
export const studioFullPack = {
	kind_examples: 'Przykłady i\u00a0studium przypadku',
	kind_adapted: 'Wersja dostosowana',
	itemExample: 'Przykład {n}',
	itemAdaptedTask: 'Wersja dostosowana, zadanie {n}',
	forPupils: 'dla uczniów',
	forTeacher: 'tylko dla nauczyciela',
	// The full study note.
	noteText: 'Wyjaśnienie (akapity oddziel pustą linią)',
	// The worksheet's parts.
	part_A: 'Część A\u00a0- podstawy',
	part_B: 'Część B\u00a0- zastosowanie',
	part_C: 'Część C\u00a0- rozszerzenie lub praca domowa',
	part_: 'Bez części',
	taskPart: 'Część',
	taskMinutes: 'Czas (min)',
	taskPoints: 'Punkty',
	taskMin: '{n}\u00a0min',
	totalPoints: 'Razem: {n}\u00a0pkt',
	// The review on the exit ticket.
	exitReviewTitle: 'Powtórka',
	checklist: 'Lista kontrolna („Czy potrafię…?”)',
	checklistEdit: 'Lista kontrolna (jedno zdanie w\u00a0wierszu)',
	checkQuestion: 'Pytanie sprawdzające',
	checkOptions: 'Odpowiedzi do wyboru (jedna w\u00a0wierszu)',
	checkAnswer: 'Poprawna odpowiedź (przepisana z\u00a0listy albo litera)',
	checkHint: 'Podpowiedź',
	checkFeedback: 'Informacja zwrotna',
	checkAdd: 'Dodaj pytanie sprawdzające',
	checkRemove: 'Usuń pytanie sprawdzające',
	// The examples and the case study.
	exSituation: 'Sytuacja',
	exAnalysis: 'Analiza',
	exShows: 'Co pokazuje przykład',
	caseStudy: 'Studium przypadku',
	caseDescription: 'Opis sytuacji',
	caseTable: 'Dane (pierwszy wiersz to nazwy kolumn; komórki oddzielone tabulatorem)',
	caseQuestions: 'Pytania do analizy',
	caseQuestionNo: 'Pytanie {n}',
	// The adapted version.
	adaptedLead: 'Ta sama lekcja prostszym językiem - dla całej klasy, bez danych o\u00a0uczniach.',
	adaptedSteps: 'Jak pracować - krok po kroku',
	adaptedStepsEdit: 'Kroki (jeden w\u00a0wierszu)',
	adaptedTasks: 'Zadania',
	// The answer key.
	keyCase: 'Studium przypadku: {title}',
	keyCheck: 'Powtórka: pytanie sprawdzające',
	// D1: the pupils' materials as one offline page (the link to the pupils' module, Phase 23).
	pupilTitle: 'Dla uczniów',
	pupilDownload: 'Pobierz materiały dla ucznia',
	pupilDownloadAdapted: 'Pobierz wersję dostosowaną',
	pupilHint:
		'Jedna strona HTML: otwiera się bez internetu, można ją wysłać uczniom albo wydrukować na\u00a0A4. Bez scenariusza, klucza odpowiedzi, quizu i\u00a0sprawdzianu.',
	// Checks.
	chk_case_answer_missing: 'Studium przypadku, pytanie {n}: brak odpowiedzi w\u00a0kluczu.',
	chk_worksheet_parts: 'Karta pracy ma części, ale brakuje części A\u00a0albo B.',
	chk_worksheet_points: '{item}: brak punktów przy zadaniu.',
	chk_worksheet_time: 'Zadania z\u00a0części A\u00a0i\u00a0B trwają razem {minutes}\u00a0min, a\u00a0lekcja ma {duration}\u00a0min.',
	chk_worksheet_work_time: 'Zadania z\u00a0części A\u00a0i\u00a0B trwają razem {minutes}\u00a0min, a\u00a0na pracę uczniów lekcja ma {work}\u00a0min. Usuń albo skróć część zadań.',
	chk_worksheet_home_time: 'Zadania z\u00a0części C\u00a0trwają razem {minutes}\u00a0min - to dużo na jedną pracę domową.',
	chk_note_short: 'Notatka do nauki ma {words}\u00a0słów - pełna notatka ma zwykle 1000-1400. Utwórz ją ponownie albo wybierz krótszy wzór.',
	chk_note_long: 'Notatka do nauki ma {words}\u00a0słów - to dużo do przeczytania; rozważ skrócenie.'
};
