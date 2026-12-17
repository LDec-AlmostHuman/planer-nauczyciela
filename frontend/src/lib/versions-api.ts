// Phase 23 Stage 3: the calls of "Wersje dla uczniów" - of a lesson (step A3) or of a homework (A5).
// `base` is the address of the versions: `lessonVersions` or `homeworkVersions`.
import { api } from './api';
import type { OwnTask, TasksPage, VersionPage, VersionsPasted, VersionsView } from './versions';

export const lessonVersions = (design: string) => `/api/studio/designs/${design}/versions`;
export const homeworkVersions = (classId: string, hid: string) => `/api/classes/${classId}/homework/${hid}/versions`;

export const getVersions = <T extends VersionsView = VersionsView>(base: string) => api<T>('GET', base);
/** One version of a lesson. */
export const getVersion = (base: string, number: number) => api<VersionPage>('GET', `${base}/${number}`);
/** One version of a homework, and a task of it corrected by hand. */
export const getTasks = (base: string, number: number) => api<TasksPage>('GET', `${base}/${number}`);
export const correctTask = (base: string, number: number, task: OwnTask) => api<TasksPage>('PUT', `${base}/${number}`, { task });
/** Without `numbers`: everyone who has none. */
export const prepareVersions = (base: string, numbers?: number[]) => api<VersionsView>('POST', base, numbers ? { numbers } : {});
export const approveVersions = (base: string, approved: boolean, numbers?: number[]) =>
	api<VersionsView>('POST', `${base}/approve`, numbers ? { approved, numbers } : { approved });
export const versionsPrompt = (base: string, number?: number) =>
	api<{ versions: number; text: string | null }>('GET', `${base}/chat${number ? `?number=${number}` : ''}`);
export const pasteVersions = (base: string, text: string, number?: number) =>
	api<VersionsPasted>('POST', `${base}/chat`, number ? { text, number } : { text });
