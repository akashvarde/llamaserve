// "What's new" in the Help panel: feature-level notes per version, newest first.
// Write these for users (what they can do now), not as a commit log.
export type WhatsNew = { version: string; items: string[] };

export const WHATS_NEW: WhatsNew[] = [
	{
		version: '0.1.0',
		items: [
			'A setup guide that gets you from zero to a running model in 3 steps',
			'Finds llama.cpp if it is already installed on your PC',
			'Shows which llama.cpp build each runtime is',
			'Presets: save your launch settings and start them in one click',
			'Last launched bar: start or stop your last model in one click',
			'Vision models (mmproj) and custom chat templates',
			'Live server console, and llama-server stops when you close the app',
			'New look: app icon, and on Windows the title bar is part of the app'
		]
	}
];
