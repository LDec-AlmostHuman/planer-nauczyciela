<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { CurriculumRequirement } from '#lib/types.ts';

	/**
	 * Phase 25 B2 (2026-12-12, the user: "Mark as optional"): a requirement the act leaves to the
	 * teacher, with its word - "fakultatywne" (fizyka's footnote, "Wymagania fakultatywne") or
	 * "do wyboru" ("Wymagania do wyboru"); the hint says what it means. Nothing for the others.
	 */
	let { optional }: { optional: CurriculumRequirement['optional'] } = $props();
</script>

{#if optional === 'do wyboru'}
	<span class="badge" title={t('plan.reqChoiceHint')}>{t('plan.reqChoice')}</span>
{:else if optional}
	<span class="badge" title={t('plan.reqOptionalHint')}>{t('plan.reqOptional')}</span>
{/if}
