// Unit materials of a class plan (Phase 05), loaded once lessons are ready and again whenever a
// run finishes. Moved out of ProgrammePanel (Phase 17) to keep the panel within its size.
import { api } from './api';
import type { MaterialsItem } from './types';

export class UnitMaterials {
	items = $state<MaterialsItem[] | null>(null);

	constructor(private readonly fail: (e: unknown) => void) {}

	async load(programmeId: string) {
		try {
			this.items = await api<MaterialsItem[]>('GET', `/api/programmes/${programmeId}/materials`);
		} catch (e) {
			this.fail(e);
		}
	}

	/** Replace one unit's materials after an edit. */
	replace(updated: MaterialsItem) {
		if (this.items) this.items = this.items.map((m) => (m.unit_index === updated.unit_index ? updated : m));
	}
}
