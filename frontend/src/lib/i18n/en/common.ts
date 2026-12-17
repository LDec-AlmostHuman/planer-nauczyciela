import type { Messages } from '../types';

export const common: Messages['common'] = {
	appName: 'Teacher planner',
	loading: 'Loading…',
	save: 'Save',
	cancel: 'Cancel',
	logout: 'Log out',
	dashboard: 'Class data',
	admin: 'Administration',
	licence: 'Licence',
	users: 'Users',
	apiKeys: 'API keys',
	studio: 'Lesson studio',
	errorGeneric: 'Something went wrong. Please try again in a moment.',
	// Phase 20: an unreadable request names the field.
	errInvalidField: 'Could not save: the field "{field}" is empty or has a wrong format.',
	errInvalidInput: 'Could not save: a field is empty or has a wrong format. Check the dates and numbers.',
	errorNetwork: 'No connection to the server.',
	featureDisabled: 'This feature is currently turned off.',
	notFound: 'Not found.',
	tooManyAttempts: 'Too many login attempts. Please try again in a few minutes.',
	demoBanner: 'Demo version - view only. You can browse the lesson studio with its materials, the class with its syllabus plan and the requirement map.',
	demoReadonly: 'Changes are not saved in the demo version.',
	demoContactTitle: 'Would you like to see Planer nauczyciela in your school?',
	demoContactBody: 'Contact us - we will prepare a real demo for your school, with the AI assistant and your own classes.',
	demoContactMail: 'Write to us: {email}',
	demoContactCopy: 'Copy the address',
	demoContactCopied: 'Copied - paste the address in your e-mail.',
	demoContactOpen: 'Open the e-mail program',
	demoContactHint: 'If no e-mail program opens, copy the address and paste it in your mailbox (e.g. Gmail, Outlook).'
};
