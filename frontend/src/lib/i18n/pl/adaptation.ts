// Polish - Phase 23 Stage 3 (the pilot teacher, 2026-12-10: the pupils' module adapts to each pupil; the user's
// decisions of 2026-12-12). A pupil is a register number; what helps, never a diagnosis. Spoken to
// the teacher on the class page and to the pupil on the lesson page; gender-neutral. NBSP written
// as the \u00a0 escape.

export const adaptation = {
	// The teacher's card "Potrzeby uczniów" (step A1).
	needsTitle: 'Potrzeby uczniów',
	needsLead:
		'Wybierz numer z\u00a0dziennika i\u00a0zaznacz, co pomaga temu uczniowi się uczyć. Zapisz tylko, co robić - bez nazwisk, orzeczeń i\u00a0diagnoz.',
	pickNumber: 'Numer ucznia w\u00a0dzienniku',
	needsEmpty: 'Nie ma jeszcze zaznaczonych potrzeb.',
	need_more_time: 'Więcej czasu',
	need_more_timeHint: 'Dłuższy czas na sprawdzianie i\u00a0spokojniejsze tempo.',
	need_shorter_texts: 'Krótsze teksty',
	need_shorter_textsHint: 'Najważniejsze treści w\u00a0kilku zdaniach.',
	need_step_by_step: 'Polecenia krok po kroku',
	need_step_by_stepHint: 'Każde zadanie podzielone na kolejne kroki.',
	need_plain_language: 'Prosty język',
	need_plain_languageHint: 'Krótkie zdania, trudne słowa wyjaśnione.',
	need_large_print: 'Większy druk',
	need_large_printHint: 'Większe litery i\u00a0odstępy na stronie lekcji.',
	need_visual_support: 'Wsparcie wizualne',
	need_visual_supportHint: 'Tabele, schematy i\u00a0przykłady obok tekstu.',
	need_fewer_tasks: 'Mniej zadań naraz',
	need_fewer_tasksHint: 'Krótsza karta pracy, jedna część lekcji naraz.',
	need_extended: 'Poziom rozszerzony',
	need_extendedHint: 'Trudniejsze zadania dla ucznia, który idzie dalej.',
	note: 'Krótka notatka (opcjonalnie)',
	notePlaceholder: 'np. najlepiej uczy się na przykładach z\u00a0codziennego życia',
	noteHint: 'Trafia do asystenta razem z\u00a0zaznaczonymi potrzebami. Nie wpisuj nazwiska, orzeczenia ani diagnozy.',
	pupilChose: 'Wybór ucznia: {list}',
	openReport: 'Raport ucznia',
	errNeeds: 'Nie rozpoznano zaznaczonej potrzeby. Odśwież stronę i\u00a0spróbuj ponownie.',
	errNote: 'Notatka może mieć najwyżej 300 znaków.',
	// The lesson page (step A1).
	lessonSignIn: 'Zaloguj się numerem i\u00a0PIN-em (nie musisz)',
	lessonSignInLead:
		'Lekcję zobaczysz też bez logowania. Po zalogowaniu Planer zapisuje przy Twoim numerze, jak chcesz się uczyć i\u00a0co robisz w\u00a0lekcji - żeby nauczyciel mógł Ci lepiej pomóc.',
	learnLeadNumber: 'Wybierz, co Ci pomaga. Zapamiętamy to przy Twoim numerze - na każdym urządzeniu. Nauczyciel też to zobaczy.',
	checkLeadShared: 'To nie jest ocena. Nauczyciel zobaczy, czy udało Ci się odpowiedzieć - dzięki temu wie, w\u00a0czym pomóc.',
	learnFailed: 'Nie udało się zapisać wyboru - działa tylko do zamknięcia tej strony.',
	privacy:
		'Lekcje możesz oglądać bez logowania - wtedy Planer nie zapisuje, kim jesteś ani co robisz. Gdy logujesz się numerem z\u00a0dziennika i\u00a0PIN-em, Planer zapisuje przy Twoim numerze Twoje prace i\u00a0oceny, to, jak chcesz się uczyć, które części lekcji otwierasz, jak długo na nich jesteś i\u00a0jak Ci poszło w\u00a0„Sprawdź, co potrafisz”. Nauczyciel to widzi; może też zaznaczyć, co pomaga Ci się uczyć, i\u00a0poprosić asystenta AI o\u00a0podsumowanie - asystent nie dostaje Twojego numeru. Planer nie zna Twojego imienia. Dane zostają, dopóki nauczyciel ich nie usunie - po końcu roku szkolnego Planer zapyta go o\u00a0to.'
};
