// English - Phase 22: a lesson prepared in the teacher's own ChatGPT or Claude chat (see the
// Polish file). Merged into the `studio` namespace by studio.ts.
export const studioChat = {
	chatTitle: 'Prepare it in your own chat',
	chatTitlePack: 'Prepare the pack in your own chat',
	chatLead:
		'ChatGPT or Claude in the browser, on your own account - no API key. Planer gives the prompt, the chat writes the answer, and Planer checks it just like an answer from the AI assistant.',
	chatWaits: 'Waiting for the chat’s answer:',
	chatFor: 'Prompt for',
	chatForAll: 'all waiting materials ({n})',
	chatStep1: '1. Copy the prompt',
	chatCopy: 'Copy prompt',
	chatCopied: 'Copied ({n} characters).',
	chatCopyManual: 'The browser did not allow copying. Select the text below and copy it (Ctrl+C).',
	chatShow: 'Show the prompt',
	chatPreparing: 'Preparing the prompt…',
	chatStep2: '2. Paste it into a new conversation',
	chatOpen: 'Open {name}',
	chatPrivacy:
		'The prompt has no pupils’ data. Do not add any in the chat. In the chat’s settings you can also turn off the use of conversations for training models.',
	chatStep3: '3. Paste the chat’s whole answer',
	chatPastePlaceholder: 'Paste the answer here - text before and after is fine, Planer finds the JSON.',
	chatPasteTo: 'The answer goes to: {name}.',
	chatLoad: 'Load the answer',
	chatLoadPack: 'Load the pack',
	chatLoadPackHint: 'Fills in all materials at once.',
	chatLoading: 'Loading…',
	chatTaken: 'Loaded: {list}. Planer is checking the answer…',
	chatMissing: 'The answer did not have: {list}. Copy the prompt again - it asks only for the missing ones.',
	chatRefused: 'not taken - the answer did not pass the checks',
	chatReason: 'Reason (to pass on to the chat): {reason}',
	chatFixCopy: 'Copy a request to fix it',
	chatFixCopied: 'Copied. Paste it into the same conversation, and the fixed answer below.',
	chatFixText:
		'Your JSON answer did not pass the checks: {reason}. Fix it and give the whole JSON object again, with no text before or after it.',
	chatBack: 'Back to the AI assistant',
	chatBackHint: 'The AI assistant from the settings then prepares what is waiting.',
	chatAltTitle: 'Alternatively: prepare the lesson in ChatGPT or Claude',
	chatAltHint:
		'On your own account in the browser, no API key. Planer gives you a prompt to copy, and you paste the chat’s answer back.',
	chatStart: 'Prepare in ChatGPT or Claude',
	chatSwitch: 'Prepare the rest in your own chat',
	chatSwitchHint: 'Taking too long, or no credit on the API account? You can prepare the waiting materials in ChatGPT or Claude.',
	errPasteEmpty: 'Paste the chat’s answer.',
	errPasteNotJson: 'There is no JSON answer in the text. Paste the chat’s whole answer - with the code block.',
	errPasteCut:
		'The answer is cut off - the chat stopped halfway. Copy the prompt again, or choose one material under “Prompt for” so the answer is shorter.',
	errPasteTooLong: 'The answer is too long (over a million characters).',
	errPasteNoMaterial: 'The answer has none of the waiting materials. Check that it answers the latest prompt.',
	errChatNotWaiting: 'Nothing is waiting for the chat’s answer any more.'
};
