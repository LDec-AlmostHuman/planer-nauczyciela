<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import ClassEditor from '#lib/components/class/ClassEditor.svelte';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import { toInput } from '#lib/classes.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { ClassData } from '#lib/types.ts';

	const id = $derived(page.params.id ?? '');
	let data = $state<ClassData | null>(null);
	let locked = $state(false);
	let error = $state('');

	onMount(async () => {
		try {
			data = await api<ClassData>('GET', `/api/classes/${id}`);
		} catch (e) {
			if (e instanceof ApiError && e.status === 423) locked = true;
			else error = errorText(e);
		}
	});
</script>

<h1>{t('classes.editTitle')}</h1>
{#if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={session.me.user.role === 'school_admin'} />
{:else if error}
	<div class="notice error">{error}</div>
{:else if data}
	<ClassEditor initial={toInput(data)} classId={data.id} profile={data.studio_profile} />
{:else}
	<p class="muted">{t('common.loading')}</p>
{/if}
