import type { gradingAdmin as source } from '../pl/gradingAdmin';

type Texts = { [K in keyof typeof source]: string };

/** English - Phase 12 "Grading rules" admin page (merged into `grading` by grading.ts). */
export const gradingAdmin: Texts = {
	adminTitle: 'Grading rules',
	adminLead: 'Percentage thresholds and the rounding rule apply to the whole school. Teachers only read them.',
	adminOnly: 'Only the school administrator sees this page.',
	noScaleYet: 'The school has no saved rules yet. Load a template as a starting point - nothing applies until you save the rules.',
	template: 'Template',
	templateLoad: 'Load',
	confirmTemplate: 'Replace the current thresholds with the template?',
	scaleName: 'Name of the rules',
	rounding: 'Rounding of the percentage (before comparing with the thresholds)',
	round_none: 'no rounding',
	round_one_decimal: 'to one decimal place',
	round_integer: 'to whole percent',
	thresholds: 'Thresholds',
	intervalHint: 'Each threshold applies from its value up to just below the next threshold; the last one up to 100% inclusive.',
	colFrom: 'From (%)',
	colLabel: 'Grade',
	colGradeValue: 'Numeric value',
	rowLabel: 'Threshold {n}',
	addRow: 'Add threshold',
	removeRow: 'Remove threshold',
	chkName: 'Enter a name for the rules.',
	chkTooFew: 'At least two thresholds are needed.',
	chkFirstZero: 'The first threshold must start at 0%.',
	chkIncreasing: 'Each next threshold must be higher than the previous one.',
	chkRange: 'Thresholds must be between 0 and 100%.',
	chkLabel: 'Each threshold needs a grade label.',
	chkValue: 'Each threshold needs a numeric value.',
	scaleOk: 'The thresholds are continuous and valid.',
	preview: 'Preview',
	previewInput: 'Percentage result',
	previewOut: '{p}% -> {label}',
	previewNone: 'outside the thresholds',
	saveScale: 'Save rules',
	scaleSaved: 'Grading rules saved.'
};
