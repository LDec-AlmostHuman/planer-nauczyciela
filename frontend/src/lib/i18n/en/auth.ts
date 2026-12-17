import type { Messages } from '../types';

export const auth: Messages['auth'] = {
	loginTitle: 'Sign in',
	loginLead: 'AI-assisted school year planning - for teachers of every subject.',
	email: 'E-mail address',
	password: 'Password',
	loginButton: 'Sign in',
	badCredentials: 'Incorrect e-mail or password.',
	changeTitle: 'Set a new password',
	changeLead: 'For security, set your own password before you start.',
	currentPassword: 'Current password',
	newPassword: 'New password (min. 10 characters)',
	changeButton: 'Change password',
	passwordTooShort: 'The password must have at least 10 characters.',
	badCurrentPassword: 'The current password is incorrect.',
	passwordChanged: 'Password changed.',
	demoTitle: 'Demo accounts',
	demoHint: 'Shown only in the test environment. Click an account to fill in the form.',
	demoUse: 'Use'
};
