import type { studioChecks as source } from '../pl/studioChecks';

type Texts = { [K in keyof typeof source]: string };

/** English - Phase 09 pre-share check messages (merged into `studio` by studio.ts). */
export const studioChecks: Texts = {
	chk_timing_proposal: 'The proposal phases take {actual}\u00a0min in total, the lesson has {expected}\u00a0min.',
	chk_timing_scenario: 'The scenario steps take {actual}\u00a0min in total, the lesson has {expected}\u00a0min.',
	chk_material_missing: 'Missing material: {kind}.',
	chk_answer_missing: '{item}: no answer in the key.',
	chk_choice_options: '{item}: a choice question needs at least two options.',
	chk_choice_answer: '{item}: the answer in the key matches none of the options. Use “Change with the assistant” at this question, or correct the key with “Edit”.',
	chk_quiz_points_unequal: '{item}: the groups have different points: A - {a}\u00a0pts, B - {b}\u00a0pts.',
	chk_quiz_questions_unequal: '{item}: the groups have different numbers of questions: A - {a}, B - {b}.',
	chk_quiz_groups_same: '{item}: questions of group B that repeat group A: {count}. At such a question choose “Change with the assistant”.',
	chk_grading_missing: 'The quiz has no grading rules.',
	chk_requirement_unchecked: 'The pack has no material with tasks and no knowledge check, so the curriculum requirements are not practised. You can add a worksheet or a spreadsheet (“Add a material to the pack”).',
	chk_calc_error: '{item}: the calculation {expr} should give {expected}.',
	chk_slide_dense: '{item}: a lot of content on one slide ({count}\u00a0points) - consider splitting it.',
	chk_vademecum_long: 'The vademecum is long ({chars}\u00a0characters) - shorter notes are easier for students.',
	chk_empty_item: '{item}: no content.',
	chk_ref_broken: '{item} refers to an item that no longer exists ({ref}).',
	chk_open_impacts: 'Not all effects of changes have been handled ({count}). Fix them or confirm they are fine.',
	chk_video_unchecked: 'The film “{title}” was last checked on {checked_on} - check that it is still available.',
	chk_video_unchecked_never: 'The film “{title}” has no date of its last availability check - check it before the lesson.',
	chk_source_gap: 'The assistant\'s note about the sources: "{text}".'
};
