// Polish - Phase 22 (the pilot teacher's prototype: "Alternatywnie: przygotuj pakiet w ChatGPT -
// Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"): a lesson prepared in the teacher's own
// ChatGPT or Claude chat. Merged into the `studio` namespace by studio.ts. NBSP written as the
// \u00a0 escape; the texts that go into the chat use plain spaces.
export const studioChat = {
	chatTitle: 'Przygotuj w\u00a0swoim czacie',
	chatTitlePack: 'Przygotuj pakiet w\u00a0swoim czacie',
	chatLead:
		'ChatGPT lub Claude w\u00a0przeglądarce, na Twoim koncie - bez klucza API. Planer daje polecenie, czat pisze odpowiedź, a\u00a0Planer sprawdza ją tak samo jak odpowiedź asystenta AI.',
	chatWaits: 'Czeka na odpowiedź z\u00a0czatu:',
	chatFor: 'Polecenie dla',
	chatForAll: 'wszystkich czekających materiałów ({n})',
	chatStep1: '1. Skopiuj polecenie',
	chatCopy: 'Kopiuj polecenie',
	chatCopied: 'Skopiowano ({n} znaków).',
	chatCopyManual: 'Przeglądarka nie pozwoliła skopiować. Zaznacz tekst poniżej i\u00a0skopiuj go (Ctrl+C).',
	chatShow: 'Pokaż polecenie',
	chatPreparing: 'Przygotowuję polecenie…',
	chatStep2: '2. Wklej je w\u00a0nowej rozmowie',
	chatOpen: 'Otwórz {name}',
	chatPrivacy:
		'Polecenie nie zawiera danych uczniów. Nie dopisuj ich w\u00a0czacie. W\u00a0ustawieniach czatu możesz też wyłączyć używanie rozmów do trenowania modeli.',
	chatStep3: '3. Wklej całą odpowiedź czatu',
	chatPastePlaceholder: 'Wklej tu odpowiedź - może być z\u00a0tekstem przed i\u00a0po, Planer sam znajdzie JSON.',
	chatPasteTo: 'Odpowiedź trafi do: {name}.',
	chatLoad: 'Wczytaj odpowiedź',
	chatLoadPack: 'Wczytaj pakiet',
	chatLoadPackHint: 'Wypełni wszystkie materiały naraz.',
	chatLoading: 'Wczytywanie…',
	chatTaken: 'Wczytano: {list}. Planer sprawdza odpowiedź…',
	chatMissing: 'W\u00a0odpowiedzi nie było: {list}. Skopiuj polecenie jeszcze raz - obejmie tylko brakujące.',
	chatRefused: 'nie przyjęto - odpowiedź nie przeszła sprawdzenia',
	chatReason: 'Powód (do przekazania czatowi): {reason}',
	chatFixCopy: 'Kopiuj prośbę o\u00a0poprawkę',
	chatFixCopied: 'Skopiowano. Wklej ją w\u00a0tej samej rozmowie, a\u00a0poprawioną odpowiedź - poniżej.',
	chatFixText:
		'Twoja odpowiedź JSON nie przeszła sprawdzenia: {reason}. Popraw ją i podaj cały obiekt JSON jeszcze raz, bez tekstu przed nim i po nim.',
	chatBack: 'Wróć do asystenta AI',
	chatBackHint: 'To, co czeka, przygotuje wtedy asystent AI z\u00a0ustawień.',
	// The new lesson and a lesson the assistant is working on.
	chatAltTitle: 'Alternatywnie: przygotuj lekcję w\u00a0ChatGPT lub Claude',
	chatAltHint:
		'Na Twoim koncie w\u00a0przeglądarce, bez klucza API. Planer da polecenie do skopiowania, a\u00a0Ty wkleisz odpowiedź czatu.',
	chatStart: 'Przygotuj w\u00a0ChatGPT lub Claude',
	chatSwitch: 'Przygotuj resztę w\u00a0swoim czacie',
	chatSwitchHint: 'Za długo albo brak środków na koncie API? Czekające materiały możesz przygotować w\u00a0ChatGPT lub Claude.',
	// Errors of the paste.
	errPasteEmpty: 'Wklej odpowiedź czatu.',
	errPasteNotJson: 'W\u00a0tekście nie ma odpowiedzi JSON. Wklej całą odpowiedź czatu - razem z\u00a0blokiem kodu.',
	errPasteCut:
		'Odpowiedź jest ucięta - czat przerwał ją w\u00a0połowie. Skopiuj polecenie jeszcze raz albo wybierz w\u00a0polu „Polecenie dla” jeden materiał, żeby odpowiedź była krótsza.',
	errPasteTooLong: 'Odpowiedź jest za długa (ponad milion znaków).',
	errPasteNoMaterial:
		'W\u00a0odpowiedzi nie ma żadnego z\u00a0czekających materiałów. Sprawdź, czy to odpowiedź na ostatnie polecenie.',
	errChatNotWaiting: 'Nic nie czeka już na odpowiedź z\u00a0czatu.'
};
