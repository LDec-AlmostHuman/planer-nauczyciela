// English - Phase 11 public student page /u/[token] (CR-04).
import type { Messages } from '../types';

export const pupil: Messages['pupil'] = {
	pageTitle: 'Your say in the lesson',
	intro: 'Your teacher is preparing a lesson and wants to hear from you.',
	topic: 'Topic: {topic}',
	anonymous: 'Anonymous - do not give your first name or surname.',
	privacy: 'We do not collect names, e-mail addresses or phone numbers. If you type them, they are removed.',
	answerLabel: 'Your question or example (optional)',
	chars: '{n}/{max}',
	choicesLabel: 'What do you choose? You can tick several.',
	prefsLabel: 'What helps you learn? You can tick several.',
	submit: 'Send answer',
	sending: 'Sending…',
	empty: 'Write a question or tick at least one answer.',
	thanksTitle: 'Thank you!',
	thanks: 'Your answer has reached your teacher. You can close this page.',
	closedTitle: 'Collecting answers has ended',
	closed: 'Your teacher is no longer collecting answers to this question. Thank you for your interest.',
	notFoundTitle: 'Question not found',
	notFound: 'This link does not work. Check it was typed exactly, or ask your teacher.',
	demo: 'This is a preview of the students\' page. In the demo version answers are not sent.',
	errRateLimited: 'Many answers have already been sent from this device. Try again in a few minutes.',
	errFull: 'This question has already collected the maximum number of answers.',
	errInvalid: 'The answer could not be accepted. Check it and try again.'
};
