// Polish - Phase 21 (plan I, the pilot teacher: "Na start: Utwórz nowy rozkład"): the year plan from the
// semester, the total hours, the scope and the assumptions. Merged into `programme`. NBSP
// written as the \u00a0 escape.
export const programmeScope = {
	scopeTitle: 'Utwórz nowy rozkład',
	scopeLead:
		'Podaj okres, liczbę godzin i\u00a0zakres materiału. Asystent zaproponuje działy i\u00a0tematy, które razem dają tę liczbę godzin, a\u00a0po Twojej akceptacji przygotuje lekcje.',
	semesterLabel: 'Okres',
	semester_year: 'Cały rok szkolny',
	semester_I: 'Semestr I',
	semester_II: 'Semestr II',
	semesterRange: '{from} - {to}, lekcje w\u00a0kalendarzu klasy: {n}',
	semesterHint: 'Koniec semestru I\u00a0przyjęto według zwykłego terminu (1 lutego albo początek ferii, jeśli są wcześniej).',
	hoursLabel: 'Łączna liczba godzin',
	hoursHelp: 'Najwyżej {max} - tyle lekcji ma ten okres w\u00a0kalendarzu klasy.',
	hoursReserve: 'Pozostałe lekcje ({n}) zostaną wolne na końcu okresu jako rezerwa.',
	// Phase 22 (C2): a class without a timetable - the rozkład in hours, as in the pilot teacher's prototype.
	semesterRangeUndated: '{from} - {to}, bez planu lekcji w\u00a0kalendarzu klasy',
	hoursHelpUndated:
		'Ile godzin ma przedmiot w\u00a0tym okresie. Klasa nie ma planu lekcji w\u00a0kalendarzu, więc rozkład będzie w\u00a0godzinach, bez dat - daty pojawią się, gdy dodasz plan lekcji w\u00a0ustawieniach klasy.',
	scopeLabel: 'Zakres materiału',
	scopePlaceholder: 'np. strategia komunikacji marki, badania marketingowe, planowanie kampanii, zasięgi i\u00a0koszty reklamy',
	assumptionsLabel: 'Dodatkowe założenia',
	assumptionsPlaceholder: 'np. przygotowanie do egzaminu zawodowego, dużo pracy projektowej, powtórka przed końcem semestru',
	scopeCreate: 'Utwórz rozkład',
	ownPrompt: 'Napisz polecenie dla asystenta samodzielnie',
	backToScope: 'Wróć do formularza rozkładu',
	errInvalidScope: 'Wpisz zakres materiału (najwyżej 2000 znaków); dodatkowe założenia również najwyżej 2000 znaków.',
	errInvalidHours: 'Liczba godzin musi być od 1\u00a0do liczby lekcji w\u00a0wybranym okresie.',
	errInvalidSemester: 'Wybierz cały rok, semestr I\u00a0albo semestr II.'
};
