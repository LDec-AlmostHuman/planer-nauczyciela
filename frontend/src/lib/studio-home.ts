/**
 * Studio home grouped by class (Phase 16, the pilot teacher: "po kliknięciu w klasę 4a rozwija się listing
 * tematów ... potem może wędrować do archiwum"; the latest topic of every class on the first page).
 * Pure functions - unit-tested in tests/studio-home.test.mjs.
 */

/** Lessons shown before the archive. */
export const RECENT = 5;

/** Phase 24 D (also the studio's class picker): the class's name, with its school year when
 * another listed class has the same name - a class kept next to its copy for the next school
 * year ("Zostaw") would otherwise be two "4A"s. Here, not in `class-year.ts`, so this module
 * stays free of imports for the Node tests. */
export function className(c: { name: string; school_year?: string }, all: { name: string; school_year?: string }[]): string {
	const twin = all.some((o) => o.name === c.name && o.school_year !== c.school_year);
	return twin && c.school_year ? `${c.name} (${c.school_year})` : c.name;
}

export interface HomeDesign {
	id: string;
	topic: string;
	class_id: string | null;
	status: string;
	updated_at: string;
}

export interface HomeClass {
	id: string;
	name: string;
	subject: string;
	/** Phase 21: the teacher's own name of the subject. */
	subject_name?: string | null;
	/** Phase 24 D: an archived class has no group; its lessons are not "quick lessons" either. */
	archived?: boolean;
	/** Phase 24 D: shown with the name when two classes share it (`className`). */
	school_year?: string;
}

export interface ClassGroup {
	/** Class id, or null for quick lessons without a class. */
	classId: string | null;
	name: string;
	subject: string | null;
	subject_name?: string | null;
	/** Newest first. */
	recent: HomeDesign[];
	archive: HomeDesign[];
	latest: HomeDesign | null;
}

/** Group lessons by class (every class listed, also without lessons); classes with the most
 * recent work first, then by name; quick lessons last. */
export function groupByClass(designs: HomeDesign[], classes: HomeClass[]): ClassGroup[] {
	const newest = [...designs].sort((a, b) => b.updated_at.localeCompare(a.updated_at));
	const group = (classId: string | null, name: string, subject: string | null, subject_name?: string | null): ClassGroup => {
		const own = newest.filter((d) => (d.class_id ?? null) === classId);
		return { classId, name, subject, subject_name, recent: own.slice(0, RECENT), archive: own.slice(RECENT), latest: own[0] ?? null };
	};
	const known = new Set(classes.map((c) => c.id));
	const shown = classes.filter((c) => !c.archived);
	const groups = shown.map((c) => group(c.id, className(c, shown), c.subject, c.subject_name));
	groups.sort((a, b) => {
		const ta = a.latest?.updated_at ?? '';
		const tb = b.latest?.updated_at ?? '';
		return tb.localeCompare(ta) || a.name.localeCompare(b.name, 'pl');
	});
	// Lessons of classes the user no longer sees (deleted) and quick lessons go to one group.
	const rest = newest.filter((d) => !d.class_id || !known.has(d.class_id));
	if (rest.length) {
		groups.push({ classId: null, name: '', subject: null, recent: rest.slice(0, RECENT), archive: rest.slice(RECENT), latest: rest[0] });
	}
	return groups;
}
