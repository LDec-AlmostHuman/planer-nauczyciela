// Polish - Phase 17: the teacher's own rozkład read from a file and the AI fill of its lessons.
// Merged into `programme`. No-break spaces as the \u00a0 escape.
export const programmeImport = {
	importRead: 'Wczytaj tematy z\u00a0tego pliku',
	importReading: 'Czytam plik…',
	importOcr: 'Rozpoznaję tekst ze skanu lub zdjęcia (strona {n} z\u00a0{total})… To może potrwać minutę.',
	importFound: 'Znalezione tematy: {n}. Sprawdź listę - jeden temat w\u00a0wierszu, w\u00a0kolejności lekcji.',
	importNone: 'Nie udało się odczytać tematów z\u00a0tego pliku. Wpisz je poniżej (jeden w\u00a0wierszu) albo dołącz wyraźniejsze zdjęcie.',
	importOcrAgain: 'Rozpoznaj ponownie (OCR)',
	importOcrHint: 'Tekst odczytano ze skanu lub zdjęcia, więc mogą się w\u00a0nim zdarzyć błędy - popraw je na liście poniżej. Jeśli masz rozkład w\u00a0Excelu, Wordzie lub pliku tekstowym, dołącz go - wczytuje się bez błędów.',
	importUnsupported: 'Tego formatu nie odczytamy. Zapisz plik jako Excel (.xlsx) albo Word (.docx) i\u00a0dołącz go ponownie.',
	importTopics: 'Tematy lekcji (jeden w\u00a0wierszu)',
	// Phase 22 (C3): a topic of several hours.
	importHoursHint: 'Temat na kilka godzin lekcyjnych zapisz z\u00a0liczbą godzin na końcu, np. „Kampania w\u00a0mediach (2\u00a0godz.)”.',
	importCreate: 'Utwórz plan z\u00a0tych tematów ({n})',
	importReplace: 'Klasa ma już plan lekcji. Zastąpić go tematami z\u00a0pliku?',
	importDone: 'Plan utworzony z\u00a0Twojego rozkładu.',
	// Phase 22 (C4): counts in the check list, and a table pasted from Excel or Word.
	importTotals: 'Tematy: {n}, godziny lekcyjne razem: {h}.',
	pasteTitle: 'Wklej tabelę z\u00a0Excela lub Worda',
	pasteLead:
		'Skopiuj w\u00a0Excelu lub Wordzie kolumny „Temat lekcji” i\u00a0„Godziny” (z\u00a0nagłówkiem albo bez) i\u00a0wklej je tutaj - jeden temat w\u00a0wierszu. Zanim cokolwiek zapiszemy, sprawdzisz listę.',
	pastePlaceholder: 'Temat lekcji\tGodziny\nCzym są dane?\t2\nDane pierwotne\t1',
	pasteCheck: 'Sprawdź wklejony rozkład',
	pasteNone: 'Nie znaleźliśmy tematów w\u00a0tym tekście. Wklej wiersze tabeli - w\u00a0każdym temat lekcji, a\u00a0obok liczbę godzin.',
	pasteReplace: 'Klasa ma już plan lekcji. Zastąpić go wklejonymi tematami?',
	fillTitle: 'Lekcje z\u00a0Twojego rozkładu mają na razie tylko tematy ({n}).',
	fillHint: 'Asystent przygotuje do każdej lekcji cele, przebieg, wymagania i\u00a0nawiązania. Twoje tematy zostaną bez zmian.',
	fillButton: 'Uzupełnij cele i\u00a0przebieg lekcji (AI)'
};
