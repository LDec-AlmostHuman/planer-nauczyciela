// Phase 24 D (Phase 20 revision 2, item 15): "Przenieś na nowy rok szkolny".

/** The school year after `id` ("2026/2027" -> "2027/2028"), as the backend's
 * `domain::class_year::next_school_year`; null for anything else. */
export function nextSchoolYear(id: string): string | null {
	const m = /^(\d{4})\/(\d{4})$/.exec(id);
	if (!m) return null;
	const [a, b] = [Number(m[1]), Number(m[2])];
	return b === a + 1 ? `${a + 1}/${b + 1}` : null;
}

/** Phase 24 E: the classes by their school, in the order the schools first appear and the
 * classes without one last; one group when all share one school (or none), so the list looks
 * as before. */
export function groupBySchool<T extends { school_name?: string | null }>(items: T[]): { school: string | null; items: T[] }[] {
	const groups: { school: string | null; items: T[] }[] = [];
	for (const i of items) {
		const school = i.school_name?.trim() || null;
		const g = groups.find((x) => x.school === school);
		if (g) g.items.push(i);
		else groups.push({ school, items: [i] });
	}
	return [...groups.filter((g) => g.school !== null), ...groups.filter((g) => g.school === null)];
}

/** The class list split for the dashboard: active classes first, archived under "Archiwum". */
export function splitArchived<T extends { archived?: boolean }>(items: T[]): { active: T[]; archived: T[] } {
	return { active: items.filter((i) => !i.archived), archived: items.filter((i) => i.archived) };
}
