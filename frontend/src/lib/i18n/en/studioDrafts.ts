import type { studioDrafts as source } from '../pl/studioDrafts';

type Texts = { [K in keyof typeof source]: string };

/** English - Phase 21: drafts and approval of each material, "Improve" with a note, the final
 * package (merged into `studio` by studio.ts). */
export const studioDrafts: Texts = {
	draftBadge: 'Draft',
	approvedBadge: 'Approved',
	approve: 'Approve',
	unapprove: 'Undo approval',
	approveHint: 'Approve the material when it is ready. Any later change makes it a draft again.',
	confirmApproveErrors: 'This material has errors to check ({n}). Approve it anyway?',
	improve: 'Improve',
	improveLabel: 'What should change in this material?',
	improvePlaceholder: 'e.g. add a task about the campaign budget, simplify the instructions',
	improveHint: 'The assistant makes the next version from the current one and your note. The current version stays in the version history.',
	improveSend: 'Prepare a new version',
	docError: 'The file {file} could not be prepared. Correct the material (Edit) or prepare a new version - until then it cannot be approved.',
	docErrorDetail: 'Technical details',
	materialErrors: 'Errors in this material',
	materialWarnings: 'Notes on this material',
	finalTitle: 'Final documents',
	finalLead: 'When every material is approved, the assistant prepares all the files at once (DOCX, PPTX, PDF) in one ZIP package.',
	finalProgress: 'Approved materials: {n} of {all}',
	finalMissing: 'Still to approve: {list}',
	finalBroken: 'Files to correct: {list}',
	finalGenerate: 'Generate final documents',
	finalReady: 'Final documents ready ({date}).',
	finalDownload: 'Download the package (ZIP)',
	finalOutdated: 'After the latest changes, approve the materials again and generate the final documents once more.',
	errMaterialDocError: 'This material cannot be approved - its file does not build. Correct it or prepare a new version.',
	errFinalNotReady: 'Approve every material first (with no file errors).',
	errFinalFailed: 'One of the files could not be prepared - the details are on the material.',
	errInvalidNote: 'A note can have at most 1000\u00a0characters.'
};
