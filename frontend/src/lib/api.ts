// Thin fetch wrapper. Errors carry the backend's stable `error` code for translation.
import { readBody } from './api-body';
import { STATIC_DEMO, demoFile, demoReadable } from './demo';

export class ApiError extends Error {
	constructor(
		public status: number,
		public code: string,
		/** Phase 20: the field of an unreadable request (`invalid_input`), e.g. "calendar.start". */
		public field?: string
	) {
		super(code);
	}
}

/** Call the backend API with JSON in and out. */
export async function api<T>(method: string, path: string, body?: unknown): Promise<T> {
	if (STATIC_DEMO) return demoApi<T>(method, path);
	let res: Response;
	try {
		res = await fetch(path, {
			method,
			credentials: 'same-origin',
			headers: body === undefined ? {} : { 'content-type': 'application/json' },
			body: body === undefined ? undefined : JSON.stringify(body)
		});
	} catch {
		throw new ApiError(0, 'network');
	}
	// 2026-12-12: an unreadable body is a network error, not `{}` (api-body.ts).
	const data = await readBody(res).catch(() => {
		throw new ApiError(0, 'network');
	});
	if (!res.ok) throw new ApiError(res.status, (data.error as string) ?? 'internal', (data.field as string) ?? undefined);
	return data as T;
}

/** POST a multipart form (file uploads); the response is JSON like every other call. */
export async function apiUpload<T>(path: string, form: FormData): Promise<T> {
	if (STATIC_DEMO) throw new ApiError(403, 'demo_readonly');
	let res: Response;
	try {
		res = await fetch(path, { method: 'POST', credentials: 'same-origin', body: form });
	} catch {
		throw new ApiError(0, 'network');
	}
	// 2026-12-12: an unreadable body is a network error, not `{}` (api-body.ts).
	const data = await readBody(res).catch(() => {
		throw new ApiError(0, 'network');
	});
	if (!res.ok) throw new ApiError(res.status, (data.error as string) ?? 'internal', (data.field as string) ?? undefined);
	return data as T;
}

/** Static demo: recorded responses for reads, a friendly refusal for every change. */
async function demoApi<T>(method: string, path: string): Promise<T> {
	if (!demoReadable(method, path)) throw new ApiError(403, 'demo_readonly');
	let res: Response;
	try {
		res = await fetch(demoFile(path));
	} catch {
		throw new ApiError(0, 'network');
	}
	if (!res.ok) throw new ApiError(res.status, 'not_found');
	// Unknown paths fall back to index.html on static hosts - treat non-JSON as not found.
	try {
		return (await res.json()) as T;
	} catch {
		throw new ApiError(404, 'not_found');
	}
}
