// Live progress of a generation (2026-11-10): what the assistant does now and the time left.
export const live = {
	reading: 'The assistant is reading the task and materials - {elapsed} so far.',
	readingHint: 'On a slower computer it can take a few minutes before the first word appears.',
	mapping: 'The assistant is matching the core curriculum requirements to the unit\'s lessons by their content ({elapsed}).',
	mappingUnit: 'The assistant is checking which core curriculum requirements this unit develops (step {i} of {n}).',
	mappingItem: 'The assistant is matching the core curriculum requirements to the unit\'s lessons one by one - by their topics and goals (step {i} of {n}).',
	writingItem: 'The assistant is writing lesson {i} of {n}.',
	writing: 'The assistant is writing - {elapsed} so far.',
	speed: '{tokens} tokens (word pieces) written, {rate} per second.',
	eta: 'About {time} left for this step.',
	etaAll: 'About {time} left in total.',
	etaUnknown: 'Estimating the time - I need the first few sentences.',
	hm: '{h} h {m} min',
	m: '{m} min',
	ms: '{m} min {s} s',
	s: '{s} s',
	underMin: 'less than a minute'
};
