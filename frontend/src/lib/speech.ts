// Phase 12 (CR-03): the browser's own speech synthesis reads the animation narration aloud.
// No voice provider, no cost, no voice likeness - only what the teacher's browser already has.

/** True when this browser can read text aloud. */
export function speechAvailable(): boolean {
	return typeof window !== 'undefined' && 'speechSynthesis' in window && 'SpeechSynthesisUtterance' in window;
}

/** Read one text aloud in Polish, replacing anything still being read. */
export function speak(text: string): void {
	if (!speechAvailable() || !text.trim()) return;
	const synth = window.speechSynthesis;
	synth.cancel();
	const u = new SpeechSynthesisUtterance(text);
	u.lang = 'pl-PL';
	const voice = synth.getVoices().find((v) => v.lang.toLowerCase().startsWith('pl'));
	if (voice) u.voice = voice;
	synth.speak(u);
}

/** Stop reading (pause, leaving the page, speech switched off). */
export function stopSpeech(): void {
	if (speechAvailable()) window.speechSynthesis.cancel();
}
