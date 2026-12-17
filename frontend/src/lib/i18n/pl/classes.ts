// Polish - class setup. Non-breaking spaces after single-letter words are real U+00A0.
export const classes = {
  newTitle: "Nowa klasa",
  editTitle: "Edycja klasy",
  newButton: "Nowa klasa",
  infoTitle: "Dane klasy",
  name: "Nazwa klasy (np. 4TR)",
  subject: "Przedmiot",
  schoolType: "Typ szkoły",
  studyForm: "Forma kształcenia",
  grade: "Klasa (rok nauki)",
  profile: "Profil lub kierunek",
  qualification: "Kwalifikacja zawodowa",
  voivodeship: "Województwo",
  schoolYear: "Rok szkolny",
  cohort: "Rozpoczęcie nauki",
  graduating: "Klasa kończąca naukę (maturalna lub dyplomowa)",
  choose: "wybierz…",
  // Phase 20 (the pilot teacher, 2026-11-18): voivodeship with the breaks, named empty fields, a way back.
  voivodeshipHint: "Decyduje o\u00a0terminie ferii zimowych.",
  // Phase 21 (the pilot teacher: "Tworzenie klas i\u00a0przedmiotów" - five fields, the rest optional).
  profilePlaceholder: "np. technik reklamy (opcjonalnie)",
  subjectPlaceholder: "np. Kampanie reklamowe, matematyka",
  lessonLength: "Czas trwania lekcji",
  lessonOwn: "inny",
  lessonOwnLabel: "Czas lekcji w\u00a0minutach",
  errLessonLength: "Czas lekcji: od 10 do 180 minut.",
  more: "Więcej o\u00a0klasie (opcjonalnie): nazwa, rok szkolny, kalendarz lekcji, ferie",
  moreTitle: "Pozostałe dane klasy",
  subjectArea: "Przedmiot w\u00a0podstawie programowej",
  subjectAreaHint:
    "Według niego asystent dobiera wymagania z\u00a0podstawy. Ustawia się sam, gdy wpisujesz przedmiot.",
  // Phase 25 B7.
  specialPrimaryHint:
    "Szkoła podstawowa dla uczniów z\u00a0niepełnosprawnością intelektualną w\u00a0stopniu umiarkowanym lub znacznym. Jako przedmiot wpisz nazwę zajęć, np. „Edukacja społeczna” - przy innej nazwie asystent korzysta z\u00a0całej podstawy.",
  // Phase 25 stage 3b.
  variant: "Wariant podstawy programowej",
  variantHint:
    "Każdy wariant ma własne wymagania. Zakres rozszerzony (III.1.R) zaznaczasz w\u00a0profilu klasy: „Przedmiot w\u00a0zakresie rozszerzonym”.",
  // Stage 3c: branżowa II has no zakres rozszerzony to point to.
  variantHintPlain: "Każdy wariant ma własne wymagania.",
  // Stage 4a: the primary levels; a bilingual class works one level up (2026/378, Tabela nr 2).
  variantHintSp:
    "Każdy poziom ma własne wymagania. W\u00a0oddziale dwujęzycznym wybierz poziom o\u00a0jeden wyżej.",
  // Stage 3d: the subject select, grouped by whether Planer has the school type's podstawa.
  subjectsWithPodstawa: "Z\u00a0podstawą programową w\u00a0Planerze",
  subjectsOther: "Pozostałe przedmioty",
  voivodeshipNone: "nie wybrano (bez ferii zimowych)",
  errMissing: "Uzupełnij: {fields}.",
  backToList: "← Dane do uzupełnienia",
  detailsSummary: "Szczegóły klasy (typ szkoły, rok szkolny, nauczyciel…)",
  none: "brak",
  // Phase 24 B (Phase 20 revision 2, item 16).
  ownOption: "inna (wpisz)",
  ownQualification: "Nazwa kwalifikacji",
  ownQualificationPlaceholder:
    "symbol i\u00a0nazwa kwalifikacji, np. z\u00a0podstawy programowej zawodu",
  save: "Zapisz klasę",
  edit: "Edytuj",
  delete: "Usuń klasę",
  confirmDelete:
    "Usunąć klasę {name} razem z\u00a0jej kalendarzem? Tej operacji nie można cofnąć.",
  back: "Wróć do danych klas",
  detailsTitle: "Szczegóły klasy",
  teacher: "Nauczyciel",
  yes: "tak",
  no: "nie",
  errInvalid: "Uzupełnij wszystkie wymagane pola klasy.",
  errNotFound: "Nie znaleziono tej klasy.",
  demoRosterTitle: "Uczniowie (dane fikcyjne - demo)",
  demoRosterNote:
    "To klasa pokazowa. W\u00a0prawdziwych klasach portal nie przechowuje danych uczniów.",
  // Phase 24 D (Phase 20 revision 2, item 15): the next school year and the archive.
  nextYear: "Przenieś na nowy rok szkolny",
  nextYearTitle: "Przenieść klasę {name} na rok szkolny {year}?",
  nextYearCopies:
    "Nowa klasa dostanie: Twój rozkład i\u00a0lekcje z\u00a0Twoimi zmianami, lekcje ze studia z\u00a0materiałami, pliki klasy, ustawienia profilu klasy oraz kalendarz roku {year} z\u00a0przerwami dla Twojego województwa.",
  nextYearLeaves:
    "Nie przechodzą: kod klasy i\u00a0lekcje udostępnione uczniom, liczba uczniów i\u00a0ich potrzeby, statusy lekcji w\u00a0planie (np. „przeprowadzona”), Twoje dni wolne (np. dni dyrektorskie) i\u00a0terminy zjazdów - dodasz je w\u00a0kalendarzu nowej klasy.",
  nextYearOld: "Obecna klasa zostaje bez zmian.",
  // Phase 25 stage 4d: a primary class whose copy follows the new text (2026/378).
  nextYearNewText:
    "W\u00a0roku szkolnym {year} klasa {grade} uczy się według nowej podstawy programowej (Dz.U. 2026 poz. 378). Lekcje w\u00a0rozkładzie przejdą bez przypisanych wymagań: w\u00a0nowej podstawie te same numery oznaczają inne wymagania, więc przypiszesz je na nowo. Lekcje ze studia zachowają wymagania starej podstawy.",
  nextYearEdb:
    "Od roku szkolnego 2027/2028 klasa VIII realizuje w\u00a0miejsce edukacji dla bezpieczeństwa podstawę przedmiotu kształcenie obronne (Dz.U. 2026 poz. 958) - według niej nowa klasa będzie planowana.",
  nextYearLevel:
    "Wariant: {from} → {to}. Możesz go zmienić w\u00a0danych nowej klasy.",
  nextYearGo: "Przenieś na {year}",
  nextYearNotice:
    "Ta klasa ma nową wersję na rok szkolny {year}. Tę możesz zarchiwizować, usunąć albo zostawić.",
  nextYearOpen: "Otwórz klasę na {year}",
  archive: "Archiwizuj",
  keep: "Zostaw",
  archivedNotice:
    "Ta klasa jest w\u00a0archiwum: nie ma jej na liście klas ani w\u00a0studiu, ale możesz ją otwierać i\u00a0zmieniać.",
  unarchive: "Przywróć z\u00a0archiwum",
  archiveSection: "Archiwum ({n})",
  errMoved: "Ta klasa ma już wersję na nowy rok szkolny.",
  // Phase 24 E: the class's school.
  school: "Szkoła",
  schoolPlaceholder: "np. Zespół Szkół nr\u00a01 w\u00a0Kielcach",
  schoolHint:
    "Na wydrukach w\u00a0miejscu nazwy z\u00a0licencji. Przydaje się, gdy uczysz w\u00a0kilku szkołach.",
  noSchool: "Bez podanej szkoły",
  errBusy:
    "Asystent jeszcze pracuje nad tą klasą (rozkład albo lekcja w\u00a0studiu). Poczekaj, aż skończy - albo wczytaj odpowiedź ze swojego czatu - i\u00a0spróbuj ponownie.",
  errNextYearUnknown:
    "Planer nie ma jeszcze kalendarza następnego roku szkolnego. Pojawi się w\u00a0aktualizacji po ogłoszeniu go przez MEN.",
  // Phase 25 B4: "Działy w tym roku".
  dzialyTitle: "Działy w\u00a0tym roku",
  dzialyAll: "wszystkie ({n})",
  dzialySome: "wybrane: {k} z\u00a0{n}",
  dzialyHint:
    "Podstawa programowa obejmuje cały etap edukacyjny. Zaznacz działy, które ta klasa realizuje w\u00a0tym roku szkolnym - plan roczny, mapa wymagań i\u00a0studio wezmą pod uwagę tylko je. Nic nie zaznaczone: wszystkie działy. Plan już utworzony się nie zmienia; wymagania lekcji można nadal wybierać z\u00a0całej podstawy.",
  dzialySave: "Zapisz działy",
  dzialySaved: "Zapisano działy na ten rok.",
  dzialyEvery: "Zaznacz wszystkie",
  dzialyNone: "Wyczyść",
  dzialyInvalid:
    "Tych działów nie ma w\u00a0podstawie programowej klasy. Odśwież stronę i\u00a0zaznacz je ponownie.",
};
