// Phase 22 (2026-12-10), B7: "Potwierdzam płatne generowanie na moim kluczu API" - the pilot teacher's
// prototype asks for it before each paid attempt ("Potwierdzam jedną płatną próbę generowania").
// With a paid API key (the teacher's own or the school's) every action that starts generation
// needs its own tick: required and never remembered - it clears once the action has gone through.
// Bielik and the teacher's own chat cost nothing, so they show no tick.
import { getAi, type AiSettings } from './ai';
import { STATIC_DEMO } from './demo';
import { payer, type Payer } from './payer';
import { session } from './session.svelte';

/** The settings as last read: for whom, when, and whose key pays. */
const known = $state<{ who: Payer; ready: boolean }>({ who: null, ready: STATIC_DEMO });
let readFor: string | null = null;
let readAt = 0;

/** Read again for another user, or after a minute (the settings may change in another tab). */
function refresh() {
	if (STATIC_DEMO) return;
	const user = session.me?.user.id ?? null;
	if (user === readFor && Date.now() - readAt < 60_000) return;
	readFor = user;
	readAt = Date.now();
	getAi()
		.then((s) => (known.who = payer(s)))
		// Without the settings nothing is blocked - the portal's own checks still apply.
		.catch(() => ((known.who = null), (readAt = 0)))
		.finally(() => (known.ready = true));
}

/** After the teacher changes the assistant ("Asystent AI" page). */
export function costSettings(s: AiSettings) {
	known.who = payer(s);
	known.ready = true;
	readFor = session.me?.user.id ?? null;
	readAt = Date.now();
}

/** One tick for one group of generate buttons (one `CostConfirm` next to them). */
export class CostGate {
	ticked = $state(false);

	constructor() {
		refresh();
	}

	get who(): Payer {
		return known.who;
	}

	/** The buttons may start generation: nothing to pay, or the cost confirmed. */
	get ok(): boolean {
		return known.ready && (known.who === null || this.ticked);
	}

	/** Runs the action; once it has gone through (not `false`), the next one needs a new tick. */
	async go<T>(action: () => Promise<T>): Promise<T> {
		const r = await action();
		if (r !== false) this.ticked = false;
		return r;
	}
}
