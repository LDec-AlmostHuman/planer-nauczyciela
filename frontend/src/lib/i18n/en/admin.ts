import type { Messages } from '../types';

export const admin: Messages['admin'] = {
	// Phase 20: one "Administration" page saying what each part is for and who needs it.
	hubLead: 'School settings - for the administrator only (head, IT). Teachers do not see this part.',
	hubUsers: 'Teacher and administrator accounts: adding, temporary passwords, disabling accounts.',
	hubLicence: 'School licence: activation code, validity and the backup of the school data.',
	hubGrading: 'School grading rules: percentage thresholds and grade scales.',
	hubApiKeys: 'For IT: connecting Planer to the e-register or the school calendar.',
	hubOnlyAdmin: 'This part is for the school administrator only.',
	usersTitle: 'Teachers and administrators',
	addTitle: 'Add account',
	fullName: 'Full name',
	role: 'Role',
	roleTeacher: 'Teacher',
	roleSchoolAdmin: 'School administrator',
	individualNote:
		'Individual licence: every account is a teacher and an admin, and each person sees only their own classes. The licence page shows how many people it allows.',
	roleSuperAdmin: 'System operator',
	addButton: 'Add',
	created: 'Account created. Pass the temporary password to this person - you will see it only once:',
	emailTaken: 'This e-mail address is already in use.',
	invalidUser: 'Enter a valid e-mail and full name.',
	teacherLimit: 'The teacher limit of the licence has been reached.',
	mustChange: 'password change pending'
};
