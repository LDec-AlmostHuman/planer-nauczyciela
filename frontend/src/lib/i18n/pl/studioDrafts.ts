// Polish - Phase 21 (the user: approve / modify / regenerate "until 'generate the final
// documents'"): drafts and approval of each material, "Popraw" with a note, the final package.
// Merged into the `studio` namespace by studio.ts. NBSP written as the \u00a0 escape.
export const studioDrafts = {
	draftBadge: 'Wersja robocza',
	approvedBadge: 'Zatwierdzony',
	approve: 'Zatwierdź',
	unapprove: 'Cofnij zatwierdzenie',
	approveHint: 'Zatwierdź materiał, gdy jest gotowy. Każda późniejsza zmiana przywraca wersję roboczą.',
	confirmApproveErrors: 'Ten materiał ma błędy do sprawdzenia ({n}). Zatwierdzić go mimo to?',
	improve: 'Popraw',
	improveLabel: 'Co zmienić w\u00a0tym materiale?',
	improvePlaceholder: 'np. dodaj zadanie o\u00a0budżecie kampanii, uprość polecenia',
	improveHint: 'Asystent przygotuje kolejną wersję z\u00a0obecnej i\u00a0Twojej uwagi. Obecna wersja zostanie w\u00a0historii wersji.',
	improveSend: 'Przygotuj nową wersję',
	docError: 'Nie udało się przygotować pliku {file}. Popraw materiał (Edytuj) albo przygotuj nową wersję - do tego czasu nie można go zatwierdzić.',
	docErrorDetail: 'Szczegóły techniczne',
	materialErrors: 'Błędy w\u00a0tym materiale',
	materialWarnings: 'Uwagi do tego materiału',
	finalTitle: 'Dokumenty końcowe',
	finalLead: 'Gdy wszystkie materiały są zatwierdzone, asystent przygotuje wszystkie pliki naraz (DOCX, PPTX, PDF) w\u00a0jednym pakiecie ZIP.',
	finalProgress: 'Zatwierdzone materiały: {n} z\u00a0{all}',
	finalMissing: 'Do zatwierdzenia: {list}',
	finalBroken: 'Pliki do poprawy: {list}',
	finalGenerate: 'Generuj dokumenty końcowe',
	finalReady: 'Dokumenty końcowe gotowe ({date}).',
	finalDownload: 'Pobierz pakiet (ZIP)',
	finalOutdated: 'Po ostatnich zmianach zatwierdź materiały ponownie i\u00a0wygeneruj dokumenty końcowe jeszcze raz.',
	errMaterialDocError: 'Tego materiału nie można zatwierdzić - jego plik się nie buduje. Popraw go albo przygotuj nową wersję.',
	errFinalNotReady: 'Najpierw zatwierdź wszystkie materiały (bez błędów plików).',
	errFinalFailed: 'Jeden z\u00a0plików nie dał się przygotować - szczegóły są przy materiale.',
	errInvalidNote: 'Uwaga może mieć najwyżej 1000\u00a0znaków.'
};
