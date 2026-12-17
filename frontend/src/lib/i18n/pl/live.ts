// Live progress of a generation (2026-11-10): what the assistant does now and the time left.
export const live = {
	reading: 'Asystent czyta polecenie i\u00a0materiały - trwa już {elapsed}.',
	readingHint: 'Na wolniejszym komputerze to może potrwać kilka minut, zanim pojawi się pierwsze słowo.',
	mapping: 'Asystent dopasowuje wymagania podstawy programowej do lekcji działu - według ich treści ({elapsed}).',
	mappingUnit: 'Asystent sprawdza, które wymagania podstawy programowej rozwija ten dział (krok {i} z {n}).',
	mappingItem: 'Asystent dopasowuje wymagania podstawy programowej do kolejnych lekcji działu - według ich tematu i celów (krok {i} z {n}).',
	writingItem: 'Asystent pisze lekcję {i} z\u00a0{n}.',
	writing: 'Asystent pisze - trwa już {elapsed}.',
	speed: 'Napisano {tokens} tokenów (fragmentów słów), {rate} na sekundę.',
	eta: 'Do końca tego etapu ok. {time}.',
	etaAll: 'Do końca całości ok. {time}.',
	etaUnknown: 'Szacuję czas - potrzebuję kilku pierwszych zdań.',
	hm: '{h}\u00a0godz. {m}\u00a0min',
	m: '{m}\u00a0min',
	ms: '{m}\u00a0min {s}\u00a0s',
	s: '{s}\u00a0s',
	underMin: 'niecała minuta'
};
