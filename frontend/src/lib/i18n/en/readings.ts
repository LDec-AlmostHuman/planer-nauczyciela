import type { Messages } from '../types';

/** English - set readings and their covers. */
export const readings: Messages['readings'] = {
	label: 'Set reading',
	none: 'none',
	option: '{title} - {author}',
	lessonReading: 'Set reading: {title} - {author}',
	coverLabel: 'Cover: {title} - {author}',
	unitReadings: 'Set readings in this unit',
	// Phase 25 B3: the podstawa's reading lists.
	listReading: 'Set reading: {text}',
	obligatory: 'obligatory',
	obligatoryHint: 'Obligatory reading under the core curriculum',
	groupObligatory: '{heading} (obligatory)',
	groupExtended: '{heading} - extended level',
	otherReadings: 'Other readings',
	fromPodstawa: 'Readings from the core curriculum'
};
