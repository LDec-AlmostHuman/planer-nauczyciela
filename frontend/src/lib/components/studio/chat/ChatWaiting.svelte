<script lang="ts">
	// Phase 22: what waits for the teacher's own chat. A material whose pasted answer did not pass
	// the checks shows the reason, worded for the chat (the check's own words), and a request to
	// fix it that the teacher copies into the same conversation.
	import { t } from '#lib/i18n/translations.ts';
	import { jobName } from '#lib/studio.ts';
	import type { StudioJob } from '#lib/studio-types.ts';

	let { waiting, onfix }: { waiting: StudioJob[]; onfix: (j: StudioJob) => void } = $props();
</script>

<p class="lead">{t('studio.chatWaits')}</p>
<ul>
	{#each waiting as j (j.id)}
		<li>
			<strong>{jobName(j)}</strong>
			{#if j.chat_error}
				<span class="bad">- {t('studio.chatRefused')}</span>
				<div class="refused">
					<small class="muted">{t('studio.chatReason', { reason: j.chat_error })}</small>
					<button type="button" class="btn secondary" onclick={() => onfix(j)}>{t('studio.chatFixCopy')}</button>
				</div>
			{/if}
		</li>
	{/each}
</ul>

<style>
	.lead { margin: 0; }
	ul { margin: 0.25rem 0 0; padding-left: 1.25rem; display: grid; gap: 0.35rem; }
	.bad { color: var(--danger, #b42318); }
	.refused { display: grid; gap: 0.35rem; justify-items: start; margin-top: 0.25rem; }
	.refused small { overflow-wrap: anywhere; }
</style>
