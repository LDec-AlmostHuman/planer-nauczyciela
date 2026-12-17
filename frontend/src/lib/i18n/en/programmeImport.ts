// English - Phase 17: the teacher's own rozkład read from a file, merged into `programme`.
export const programmeImport = {
	importRead: 'Read the topics from this file',
	importReading: 'Reading the file…',
	importOcr: 'Recognising text in the scan or photo (page {n} of {total})… This can take a minute.',
	importFound: 'Topics found: {n}. Check the list - one topic per line, in lesson order.',
	importNone: 'No topics could be read from this file. Type them below (one per line) or attach a clearer photo.',
	importOcrAgain: 'Recognise again (OCR)',
	importOcrHint: 'The text was read from a scan or photo, so it may contain errors - fix them in the list below. If you have the syllabus in Excel, Word or a text file, attach that instead - it reads without errors.',
	importUnsupported: 'This format cannot be read. Save the file as Excel (.xlsx) or Word (.docx) and attach it again.',
	importTopics: 'Lesson topics (one per line)',
	// Phase 22 (C3): a topic of several hours.
	importHoursHint: 'Write a topic of several lesson hours with its hours at the end, e.g. "Media campaign (2 godz.)".',
	importCreate: 'Create the plan from these topics ({n})',
	importReplace: 'The class already has a lesson plan. Replace it with the topics from the file?',
	importDone: 'Plan created from your syllabus.',
	// Phase 22 (C4): counts in the check list, and a table pasted from Excel or Word.
	importTotals: 'Topics: {n}, lesson hours in total: {h}.',
	pasteTitle: 'Paste a table from Excel or Word',
	pasteLead:
		'Copy the "Lesson topic" and "Hours" columns in Excel or Word (with or without the header) and paste them here - one topic per row. You check the list before anything is saved.',
	pastePlaceholder: 'Lesson topic\tHours\nWhat is data?\t2\nPrimary data\t1',
	pasteCheck: 'Check the pasted syllabus',
	pasteNone: 'No topics found in this text. Paste the table rows - each with a lesson topic and its hours next to it.',
	pasteReplace: 'The class already has a lesson plan. Replace it with the pasted topics?',
	fillTitle: 'The lessons from your syllabus have topics only so far ({n}).',
	fillHint: 'The assistant prepares goals, course, requirements and references for each lesson. Your topics stay as they are.',
	fillButton: 'Fill in goals and lesson course (AI)'
};
