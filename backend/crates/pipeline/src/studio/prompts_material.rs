//! Studio prompts per material kind (Polish), moved out of `prompts.rs` in Phase 21 when
//! the pilot teacher's nine materials came in. Every kind the assistant makes has its own arm - none falls
//! back to another kind's text.
//!
//! Phase 22: the note, worksheet, presentation and exit ticket follow the pack of the pilot teacher's
//! prototype (his prompt: a theory text of 1000-1400 words, at least four examples
//! and a case study with data, 8-14 slides, a worksheet of 10-12 tasks in parts A/B/C with time
//! and points, an adapted version, a check question with a hint and feedback).

/// What each material must contain.
pub fn material(kind: &str) -> &'static str {
    match kind {
        "animation" => {
            "Animacja startowa (opcjonalna, odtwarzana w przeglądarce z syntetycznym głosem): 6-12 scen, każda 2-40 sekund, \
razem 30-180 sekund, zgodnie z pomysłem animacji z propozycji. Dla każdej sceny: tekst lektora (krótkie zdania), opis tego, co widać, \
krótki napis na ekranie. Animacja wprowadza w temat i kończy się pytaniem do klasy."
        }
        "scenario" => {
            "Scenariusz dla nauczyciela w standardowym układzie polskiego scenariusza lekcji: cele operacyjne (\"Uczeń ...\"), \
cele w języku ucznia (student_goals: \"Poznam...\", \"Dowiem się...\", \"Wyjaśnię...\"), metody pracy (np. pogadanka, \
praca z tekstem, praca z mapą), formy pracy (indywidualna, grupowa, zbiorowa), środki dydaktyczne (aids), wymagana \
wiedza wstępna, kroki w trzech fazach - phase: intro (faza wprowadzająca: organizacja, temat i cel, nawiązanie do \
wiedzy uczniów), main (faza realizacyjna) i summary (faza podsumowująca: pytania sprawdzające, refleksja uczniów) - \
zgodne z fazami propozycji (minuty), co mówi i robi nauczyciel, wyjaśnienia, przykładowe odpowiedzi uczniów, typowe \
błędy i sposoby pomocy, zakończenie ze sprawdzeniem kryteriów sukcesu; refs każdego kroku wskazują zadania, pytania \
i slajdy używane w tym kroku."
        }
        "presentation" => {
            "Prezentacja: 8-14 slajdów; przy nowym materiale najpierw konkretny przykład, potem nazwa i uogólnienie; \
krótkie punkty (maks. 5 na slajd), jasne polecenia, notatki dla nauczyciela; refs wskazują zadania, pytania i przykłady \
pokazane na slajdzie."
        }
        "worksheet" => {
            "Karta pracy w trzech częściach (part): A - podstawy (3-4 zadania: najpierw jedno zadanie rozwiązane, kind worked, \
z krokami, potem zadania z pomocą, guided, ze wskazówkami), B - zastosowanie (4-5 zadań na danych: tabela, opis sytuacji, \
liczby - dane wpisane w poleceniu), C - rozszerzenie lub praca domowa (2-3 zadania samodzielne, independent). Razem 10-12 \
zadań. Przy każdym zadaniu: czas w minutach (minutes), punkty (points), odpowiedź z rozwiązaniem do klucza nauczyciela \
(answer: wynik i krótkie uzasadnienie, przy zadaniach otwartych - za co punkty), liczba linii na odpowiedź i poprawę (lines). \
Zadania z części A i B mieszczą się w czasie lekcji przeznaczonym na pracę z kartą; część C może być pracą domową. \
Poziom zadań odpowiada wiekowi, etapowi i trudności podanym wyżej: zadanie samodzielne jest wyzwaniem, nie powtórzeniem \
przykładu - w szkole ponadpodstawowej wymaga analizy, interpretacji lub zastosowania wiedzy w nowej sytuacji."
        }
        "vademecum" => {
            "Vademecum ucznia: najważniejsze pojęcia, procesy, wzory i przykłady - maksymalnie na dwóch stronach A4."
        }
        "quiz" => {
            "Sprawdzenie wiedzy (kartkówka): na 10-15 minut (minutes), dwie równoważne grupy A i B o tej samej trudności i liczbie punktów, \
ale z innymi pytaniami - w grupie B żadne pytanie nie powtarza się z grupy A (inna część tematu, inny przykład albo inne dane), zadania zgodne z wymaganiami \
(rozpoznawanie, wyjaśnianie, analiza, obliczanie lub projektowanie), punkty, odpowiedzi do klucza, zasada oceniania. Pytaj o treść lekcji - nigdy o jej cele, kryteria sukcesu, kody wymagań ani o samo sprawdzenie (punkty, ocenianie). Zadania z liczeniem (calc) tylko wtedy, gdy temat wymaga obliczeń."
        }
        // Phase 21 (the pilot teacher's nine materials).
        "note" => {
            "Notatka do nauki (teoria) - pełny tekst, z którego uczeń uczy się sam, 1000-1400 słów w polach text, w sekcjach \
w tej kolejności: 1) czym to jest - definicje i najważniejsze pojęcia, 2) dlaczego to ważne - zastosowanie w życiu, w nauce \
lub w zawodzie, 3) krok po kroku - jak to działa albo jak to zastosować, 4) czym to nie jest - kontrprzykłady i przypadki \
graniczne, 5) typowe błędy i jak ich uniknąć, 6) podsumowanie. Słowniczek i \"Zapamiętaj\" mają własne pola - nie rób z nich sekcji. Każda sekcja: tytuł (title), wyjaśnienie pełnymi zdaniami \
(text - akapity oddzielone pustą linią) i 2-5 krótkich punktów do zapamiętania (points). Do tego słowniczek najważniejszych \
pojęć (terms: pojęcie, wyjaśnienie, przykład; 5-10 pojęć) i 3-5 zdań \"Zapamiętaj\" (remember). Język dostosowany do wieku \
uczniów, bez zbędnych dygresji, zgodny z celem i wymaganiami lekcji."
        }
        // Phase 22 (the pilot teacher's "Przykłady" and "Wersja dostosowana").
        "examples" => {
            "Przykłady i studium przypadku: 4-6 przykładów (examples) z życia, z otoczenia uczniów lub z zawodu (w szkole \
branżowej i technikum - z branży), każdy: tytuł, sytuacja z danymi (situation), analiza krok po kroku (analysis) i co \
pokazuje przykład - reguła albo wniosek (shows). Przykłady różnią się od siebie; co najmniej jeden pokazuje typowy błąd \
albo przypadek graniczny. Studium przypadku (case_study): realistyczna, wymyślona sytuacja (description, 1-3 akapity) \
z danymi w tabeli (table: pierwszy wiersz to nazwy kolumn, potem 3-10 wierszy; pusta lista, gdy dane są w opisie) i 3-5 \
pytań do analizy (questions) z oczekiwaną odpowiedzią do klucza nauczyciela (answer). Dane i nazwy wymyślone - bez \
prawdziwych nazwisk i firm."
        }
        "adapted" => {
            "Wersja dostosowana dla uczniów, którym potrzeba prostszego wyjaśnienia (dla całej klasy, bez danych o uczniach): \
te same cele i to samo minimum wymagań co lekcja, prostszy język - krótkie zdania, jedno polecenie w zdaniu, trudne słowa \
wyjaśnione w nawiasie. sections: 2-4 krótkie sekcje najważniejszej teorii (title, text - kilka krótkich zdań, points - \
2-4 punkty); steps: 3-6 kroków, jak pracować z zadaniami; tasks: 4-6 prostszych zadań sprawdzających te same \
umiejętności co karta pracy (mniej danych naraz, polecenie podzielone na kroki w steps, wskazówki w hints, pierwsze \
zadanie rozwiązane jako przykład - kind worked), part A lub B, minutes, points, odpowiedź do klucza (answer)."
        }
        "test" => {
            "Sprawdzian: dwie równoważne grupy A i B o tej samej trudności i tej samej liczbie punktów, ale z innymi pytaniami \
(inne dane, przykłady albo część tematu), 8-15 zadań w grupie, \
obejmujących wszystkie wymagania (od odtwarzania przez rozumienie do zastosowania i analizy); punkty przy każdym zadaniu; \
w answer odpowiedź, a przy zadaniach otwartych kryteria przyznawania punktów. Skala ocen (scale) od najwyższej oceny \
w dół, z progami procentowymi typowymi dla polskiej szkoły, np. celujący (6) 98, bardzo dobry (5) 90, dobry (4) 75, \
dostateczny (3) 50, dopuszczający (2) 30, niedostateczny (1) 0. Pytaj o treść lekcji - nigdy o jej cele, kryteria sukcesu, kody wymagań ani o samo sprawdzenie (punkty, ocenianie). Zadania z liczeniem (calc) tylko wtedy, gdy temat wymaga obliczeń."
        }
        "exit_ticket" => {
            "Bilet wyjścia: 2-4 krótkie polecenia na koniec lekcji, do wypełnienia w 2-3 minuty: sprawdzenie najważniejszej \
rzeczy z lekcji (open), samoocena opanowania celu (scale, opcje np. \"rozumiem\", \"częściowo\", \"nie rozumiem\"), \
ewentualnie pytanie wyboru (choice) lub pytanie ucznia do nauczyciela (open). Do biletu powtórka: checklist - 3-5 zdań \
samooceny \"Czy potrafię ...?\" zgodnych z kryteriami sukcesu; check - jedno pytanie sprawdzające z jedną poprawną \
odpowiedzią (correct) i dwiema wiarygodnymi, ale błędnymi (wrong) - uczniowie zobaczą je razem jako trzy odpowiedzi do \
wyboru - podpowiedź przed odpowiedzią (hint) i informacja zwrotna, dlaczego poprawna odpowiedź jest poprawna \
(feedback)."
        }
        "spreadsheet" => {
            "Arkusz kalkulacyjny: 1-3 arkusze z danymi związanymi z tematem lekcji (pierwszy wiersz: nazwy kolumn, potem \
5-20 wierszy danych) i polecenia dla uczniów krok po kroku (tasks). W komórkach, które uczniowie mają obliczyć, wpisz \
formułę zaczynającą się od \"=\" - zawsze w składni angielskiej Excela (SUM, AVERAGE, IF, ROUND, COUNTIF ...), \
argumenty oddzielone przecinkiem, kropka dziesiętna w liczbach wewnątrz formuł, odwołania tylko do komórek tego \
samego arkusza (np. =B2*C2, =SUM(D2:D11)). Liczby w danych bez jednostek (jednostka w nazwie kolumny). Nazwy arkuszy \
krótkie (do 28 znaków). W uczniowskim pliku komórki z formułami będą puste i zaznaczone na żółto."
        }
        // Built from the other materials (the answer key) or unknown: nothing to ask for.
        _ => "",
    }
}
