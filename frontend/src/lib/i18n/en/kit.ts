// Laptop kit status lights (Phase 15).
import type { Messages } from '../types';

export const kit: Messages['kit'] = {
	label: 'Planner status',
	portal: 'Planner',
	db: 'Database',
	gateway: 'AI gateway',
	model: 'Bielik (AI)',
	modelCloud: 'AI assistant (Claude / ChatGPT)',
	summaryReadyCloud: 'Ready - the AI assistant works over the internet',
	// Phase 22: the kit started for the teacher's own ChatGPT or Claude chat.
	modelChat: 'AI assistant (your chat: ChatGPT / Claude)',
	summaryReadyChat: 'Ready - you prepare lessons in your own chat',
	offline: 'Works offline',
	ok: 'running',
	wait: 'getting ready…',
	off: 'not running',
	model_downloading: 'downloading the model: {percent}%',
	model_loading: 'loading into memory',
	model_starting: 'starting',
	model_cloud: 'cloud model',
	model_chat: 'in the browser',
	offline_cloud: 'needs internet (cloud model)',
	summaryReady: 'Ready - works without internet',
	summaryWait: 'Getting the planner ready…',
	summaryOff: 'The planner is not responding',
	firstRunHint: 'The first time, downloading the model takes a quarter of an hour or longer. Keep the computer on and this page open.'
};
