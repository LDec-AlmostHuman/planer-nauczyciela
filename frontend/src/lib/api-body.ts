// The body of an API answer (2026-12-12). A body that cannot be read at all - the request was cut
// off, e.g. by leaving the page while it loaded - is no answer, so it throws; `api` makes that a
// network error. The old `res.json().catch(() => ({}))` turned it into `{}` on a 200, which the
// caller took for its data: the class page's homework card read `{}.items.length` and another
// card called `.find` on `{}` (seen while taking the v8 manual's screenshots). An empty or
// non-JSON body that was read whole is `{}`, as before (a 204, an empty 200).

/** Thrown when the body could not be read. */
export class BodyUnreadable extends Error {}

export async function readBody(res: Response): Promise<Record<string, unknown>> {
	let text: string;
	try {
		text = await res.text();
	} catch {
		throw new BodyUnreadable('body unreadable');
	}
	if (!text) return {};
	try {
		return JSON.parse(text);
	} catch {
		return {};
	}
}
