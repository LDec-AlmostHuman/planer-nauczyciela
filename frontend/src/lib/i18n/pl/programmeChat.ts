// Polish - Phase 22 (B5, the pilot teacher's prototype: the rozkład in the teacher's own ChatGPT or Claude
// chat). The steps' texts (copy, open, paste) are the studio's (`studio.chat*`); these are the
// plan's own. Merged into `programme`. NBSP written as the \u00a0 escape.
export const programmeChat = {
	chatTitle: 'Przygotuj rozkład w\u00a0swoim czacie',
	chatTitlePack: 'Przygotuj wszystkie działy w\u00a0swoim czacie',
	chatOutline: 'Rozkład: działy i\u00a0liczba lekcji',
	chatUnit: 'Dział {i}: {title}',
	// 2026-12-11: the działy's unit materials in the chat.
	chatTitleMaterials: 'Przygotuj materiały do działów w\u00a0swoim czacie',
	chatTitleMaterialsPack: 'Przygotuj materiały do wszystkich działów w\u00a0swoim czacie',
	chatUnitMaterials: 'Materiały do działu {i}: {title}',
	chatLoadPackMaterials: 'Wczytaj materiały',
	// Phase 25 B6: the requirements of a plan moved onto the new podstawa, in the chat.
	chatTitleRequirements: 'Przypisz wymagania nowej podstawy w\u00a0swoim czacie',
	chatTitleRequirementsPack: 'Przypisz wymagania nowej podstawy do wszystkich działów w\u00a0swoim czacie',
	chatUnitRequirements: 'Wymagania do działu {i}: {title}',
	chatLoadPackRequirements: 'Wczytaj wymagania',
	chatForAll: 'wszystkich czekających działów ({n})',
	chatLoadPack: 'Wczytaj działy',
	chatLoadPackHint: 'Wypełni wszystkie działy z\u00a0odpowiedzi naraz. Gdy czat nie zmieści wszystkich, wybierz w\u00a0polu „Polecenie dla” jeden dział.',
	chatAfterOutline: 'Po wczytaniu działów sprawdzisz je i\u00a0poprawisz w\u00a0edytorze, zanim czat rozpisze lekcje.',
	chatAltTitle: 'Alternatywnie: przygotuj rozkład w\u00a0ChatGPT lub Claude',
	chatAltHint:
		'Na Twoim koncie w\u00a0przeglądarce, bez klucza API. Planer da polecenie do skopiowania - najpierw działy, potem lekcje - a\u00a0Ty wkleisz odpowiedzi czatu.',
	chatStart: 'Przygotuj w\u00a0ChatGPT lub Claude',
	chatSwitch: 'Przygotuj resztę w\u00a0swoim czacie',
	chatSwitchHint: 'Za długo albo brak środków na koncie API? Czekające działy możesz przygotować w\u00a0ChatGPT lub Claude.',
	chatBackHint: 'To, co czeka, przygotuje wtedy asystent AI z\u00a0ustawień.',
	errPasteNoUnit: 'W\u00a0odpowiedzi nie ma żadnego z\u00a0czekających działów. Sprawdź, czy to odpowiedź na ostatnie polecenie.'
};
