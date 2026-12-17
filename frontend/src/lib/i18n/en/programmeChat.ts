// English - Phase 22 (B5): the year plan in the teacher's own ChatGPT or Claude chat. The steps'
// texts are the studio's (`studio.chat*`). Merged into `programme`.
export const programmeChat = {
	chatTitle: 'Prepare the syllabus in your own chat',
	chatTitlePack: 'Prepare all units in your own chat',
	chatOutline: 'Syllabus: units and lesson counts',
	chatUnit: 'Unit {i}: {title}',
	// 2026-12-11: the działy's unit materials in the chat.
	chatTitleMaterials: 'Prepare the unit materials in your own chat',
	chatTitleMaterialsPack: 'Prepare the materials of all units in your own chat',
	chatUnitMaterials: 'Materials for unit {i}: {title}',
	// Phase 25 B6: the requirements of a plan moved onto the new podstawa, in the chat.
	chatTitleRequirements: "Assign the new curriculum's requirements in your chat",
	chatTitleRequirementsPack: "Assign the new curriculum's requirements to every unit in your chat",
	chatUnitRequirements: 'Requirements for unit {i}: {title}',
	chatLoadPackRequirements: 'Load requirements',
	chatLoadPackMaterials: 'Load the materials',
	chatForAll: 'all waiting units ({n})',
	chatLoadPack: 'Load the units',
	chatLoadPackHint: 'Fills every unit of the answer at once. If the chat cannot fit them all, pick one unit under "Prompt for".',
	chatAfterOutline: 'Once the units are loaded, you check and correct them in the editor before the chat writes the lessons.',
	chatAltTitle: 'Alternatively: prepare the syllabus in ChatGPT or Claude',
	chatAltHint:
		'On your own account in the browser, no API key. The planner gives you a prompt to copy - first the units, then the lessons - and you paste the chat\'s answers back.',
	chatStart: 'Prepare in ChatGPT or Claude',
	chatSwitch: 'Prepare the rest in your own chat',
	chatSwitchHint: 'Taking too long, or no credit left on the API account? The waiting units can be prepared in ChatGPT or Claude.',
	chatBackHint: 'The AI assistant from the settings then prepares what is waiting.',
	errPasteNoUnit: 'The answer has none of the waiting units. Check that it answers the latest prompt.'
};
