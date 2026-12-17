// English - Phase 10 core curriculum updates.
import type { Messages } from '../types';

export const curriculum: Messages['curriculum'] = {
	bannerTitle: 'Core curriculum changed - check the impact on your plan',
	bannerBody: 'Updates to review: {n}.',
	bannerLink: 'Review changes',
	title: 'Core curriculum changes',
	lead: 'A new version of the core curriculum has been published. Check what changed and which lessons it affects, then approve the update or skip it.',
	empty: 'Nothing to review.',
	back: 'Back to the lesson studio',
	classLabel: 'Class: {name}',
	document: '{title}, version {version}',
	published: 'Published: {date}',
	received: 'Notification of {date}',
	source: 'Source document',
	diffTitle: 'What changed',
	added: 'Added: {n}',
	removed: 'Removed: {n}',
	changed: 'Changed: {n}',
	oldText: 'Was',
	newText: 'Now',
	noDiff: 'No changes in the requirements.',
	affectedTitle: 'Affected lessons',
	affectedNone: 'No lesson uses a changed or removed requirement.',
	affectedLesson: 'Lesson {n}: {topic}',
	approve: 'Approve update',
	dismiss: 'Skip',
	approveHint: 'Approving sets the new curriculum version for the class and updates the text of changed requirements in the lessons. Fix lessons with removed requirements yourself.',
	confirmApprove: 'Approve the core curriculum update for class {name}?',
	confirmDismiss: 'Skip this update? The plan of class {name} stays unchanged.'
};
