<script lang="ts">
	import { REPORT_MS, PartClock } from '#lib/pupil-activity.ts';
	import { pupil, reportActivity } from '#lib/pupil-session.svelte.ts';

	/**
	 * Phase 23 Stage 3, step A2 (the user, 2026-12-12: "Planer records what they do"): while a
	 * signed-in pupil has a part of the lesson on screen, its opening and the time on it go to
	 * the server - every half a minute, when they change the part and when they leave. Nobody
	 * signed in: nothing is sent. Draws nothing.
	 */
	let { code, lesson, part }: { code: string; lesson: string; part: string } = $props();

	const number = $derived(pupil.me?.adapts ? pupil.me.number : null);

	$effect(() => {
		if (number === null || !part) return;
		const shown = part;
		const visible = () => document.visibilityState === 'visible';
		const clock = new PartClock(Date.now(), visible());
		const flush = () => {
			const seconds = clock.take(Date.now());
			if (seconds > 0) reportActivity(code, lesson, { part: shown, seconds });
		};
		const show = () => {
			clock.show(Date.now(), visible());
			if (!visible()) flush();
		};
		const touch = () => clock.touch(Date.now());
		const inputs = ['pointerdown', 'keydown', 'scroll'] as const;
		reportActivity(code, lesson, { part: shown, opened: true });
		const timer = setInterval(flush, REPORT_MS);
		document.addEventListener('visibilitychange', show);
		window.addEventListener('pagehide', flush);
		for (const i of inputs) window.addEventListener(i, touch, { passive: true });
		return () => {
			flush();
			clearInterval(timer);
			document.removeEventListener('visibilitychange', show);
			window.removeEventListener('pagehide', flush);
			for (const i of inputs) window.removeEventListener(i, touch);
		};
	});
</script>
