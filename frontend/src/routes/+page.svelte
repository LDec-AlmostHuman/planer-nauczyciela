<script lang="ts">
	import { goto } from '$app/navigation';
	import { to } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';

	// Phase 16 (the pilot teacher): the lesson studio is the first page; the class data ("Dane do
	// uzupełnienia") moved to /klasy. Users without the studio (super admin) go to the class list.
	$effect(() => {
		if (!session.me) return;
		const role = session.me.user.role;
		goto(to(role === 'teacher' || role === 'school_admin' ? '/studio' : '/klasy'), { replaceState: true });
	});
</script>

<p class="muted">{t('common.loading')}</p>
