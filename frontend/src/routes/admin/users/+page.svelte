<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api.ts';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { Role, User } from '#lib/types.ts';

	let users = $state<User[]>([]);
	let locked = $state(false);
	let email = $state('');
	let fullName = $state('');
	let role = $state<Role>('teacher');
	const individual = $derived(session.me?.licence?.holder === 'teacher');
	let error = $state('');
	let created = $state<{ email: string; password: string } | null>(null);
	let busy = $state(false);

	const ROLE: Record<Role, TKey> = {
		teacher: 'admin.roleTeacher',
		school_admin: 'admin.roleSchoolAdmin',
		super_admin: 'admin.roleSuperAdmin'
	};

	async function load() {
		try {
			users = await api<User[]>('GET', '/api/admin/users');
		} catch (e) {
			if (e instanceof ApiError && e.status === 423) locked = true;
			else error = errorText(e);
		}
	}

	onMount(load);

	async function add(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		created = null;
		try {
			const r = await api<{ user: User; temporary_password: string }>('POST', '/api/admin/users', {
				email,
				full_name: fullName,
				role: individual ? 'school_admin' : role
			});
			created = { email: r.user.email, password: r.temporary_password };
			email = '';
			fullName = '';
			await load();
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

<h1>{t('admin.usersTitle')}</h1>

{#if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={true} />
{:else}
	<section class="card">
		<ul class="list">
			{#each users as u (u.id)}
				<li>
					<span>{u.full_name} <span class="muted">{u.email}</span></span>
					<span class="muted">
						{t(ROLE[u.role])}{u.must_change_password ? ` - ${t('admin.mustChange')}` : ''}
					</span>
				</li>
			{/each}
		</ul>
	</section>

	<section class="card">
		<h2>{t('admin.addTitle')}</h2>
		{#if individual}<p class="muted">{t('admin.individualNote')}</p>{/if}
		<form onsubmit={add} class="grid">
			<div class="field">
				<label for="name">{t('admin.fullName')}</label>
				<input id="name" bind:value={fullName} required />
			</div>
			<div class="field">
				<label for="email">{t('auth.email')}</label>
				<input id="email" type="email" bind:value={email} required />
			</div>
			<!-- Phase 24 E: on an individual licence every account is a teacher and an admin (the
			     note stands above the form). -->
			{#if !individual}
				<div class="field">
					<label for="role">{t('admin.role')}</label>
					<select id="role" bind:value={role}>
						<option value="teacher">{t('admin.roleTeacher')}</option>
						<option value="school_admin">{t('admin.roleSchoolAdmin')}</option>
					</select>
				</div>
			{/if}
			<div class="actions"><button class="btn" disabled={busy}>{t('admin.addButton')}</button></div>
		</form>
		{#if error}<div class="notice error">{error}</div>{/if}
		{#if created}
			<div class="notice ok">
				{t('admin.created')} <strong>{created.email}</strong> <span class="code">{created.password}</span>
			</div>
		{/if}
	</section>
{/if}

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0 1rem; align-items: end; }
	.actions { margin-bottom: 0.9rem; }
</style>
