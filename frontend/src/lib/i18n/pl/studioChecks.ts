// Polish - Phase 09 pre-share check messages, one per check code (`chk_{code}`). Merged into the
// `studio` namespace by studio.ts. {item} is a readable item label, {kind} a material name,
// {ref} the label of a linked item. Real U+00A0 after single-letter words and in "{n} min".
export const studioChecks = {
	chk_timing_proposal: 'Etapy propozycji trwają razem {actual}\u00a0min, a\u00a0lekcja ma {expected}\u00a0min.',
	chk_timing_scenario: 'Kroki scenariusza trwają razem {actual}\u00a0min, a\u00a0lekcja ma {expected}\u00a0min.',
	chk_material_missing: 'Brakuje materiału: {kind}.',
	chk_answer_missing: '{item}: brak odpowiedzi w\u00a0kluczu.',
	chk_choice_options: '{item}: pytanie wyboru potrzebuje co najmniej dwóch odpowiedzi do wyboru.',
	chk_choice_answer: '{item}: odpowiedź w\u00a0kluczu nie pasuje do żadnej z\u00a0odpowiedzi do wyboru. Przy tym pytaniu wybierz „Zmień z\u00a0asystentem” albo popraw klucz przez „Edytuj”.',
	chk_quiz_points_unequal: '{item}: grupy mają różną liczbę punktów: A\u00a0- {a}\u00a0pkt, B\u00a0- {b}\u00a0pkt.',
	chk_quiz_questions_unequal: '{item}: grupy mają różną liczbę pytań: A\u00a0- {a}, B\u00a0- {b}.',
	chk_quiz_groups_same: '{item}: pytania w\u00a0grupie B, które powtarzają się z\u00a0grupy A: {count}. Przy takim pytaniu wybierz „Zmień z\u00a0asystentem”.',
	chk_grading_missing: 'Kartkówka nie ma zasad oceniania.',
	chk_requirement_unchecked: 'W\u00a0pakiecie nie ma materiału z\u00a0zadaniami ani sprawdzenia wiedzy, więc wymagania programowe nie są przećwiczone. Możesz dodać kartę pracy albo arkusz kalkulacyjny („Dodaj materiał do pakietu”).',
	chk_calc_error: '{item}: obliczenie {expr} powinno dać {expected}.',
	chk_slide_dense: '{item}: dużo treści na jednym slajdzie ({count}\u00a0punktów) - rozważ podział.',
	chk_vademecum_long: 'Vademecum jest długie ({chars}\u00a0znaków) - uczniom łatwiej korzystać z\u00a0krótszych notatek.',
	chk_empty_item: '{item}: brak treści.',
	chk_ref_broken: '{item} odwołuje się do elementu, którego już nie ma ({ref}).',
	chk_open_impacts: 'Nie wszystkie skutki zmian zostały obsłużone ({count}). Popraw je albo potwierdź, że są w\u00a0porządku.',
	// Phase 12 (CR-03): a film in the sources was never checked, or more than 90 days ago.
	chk_video_unchecked: 'Film „{title}” sprawdzono ostatnio {checked_on} - sprawdź, czy nadal jest dostępny.',
	chk_video_unchecked_never: 'Film „{title}” nie ma zapisanej daty sprawdzenia dostępności - sprawdź go przed lekcją.',
	chk_source_gap: 'Uwaga asystenta do źródeł: „{text}”.'
};
