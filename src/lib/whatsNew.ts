// "What's new" in the Help panel: feature-level notes per version, newest first.
// Write these for users (what they can do now), not as a commit log.
export type WhatsNew = { version: string; items: string[] };

export const WHATS_NEW: WhatsNew[] = [
	{
		version: '0.2.0',
		items: [
			'Windows installer and portable .exe',
			'A setup guide that gets you from zero to a running model in 3 steps',
			'Last launched: start or stop your last model in one click',
			'Finds llama.cpp if it is already installed on your PC, and shows which build each runtime is',
			'Chat template: pick a .jinja file when a model has none built in',
			'Help panel: report an issue, known issues and what’s new',
			'New look: app icon, the title bar is part of the app on Windows, and it opens maximized'
		]
	},
	{
		version: '0.1.0',
		items: [
			'GGUF model discovery from your own folders',
			'llama.cpp runtime selection',
			'Presets: save model settings and launch arguments, start them in one click',
			'Vision models (mmproj)',
			'Portable workspace: settings and presets live in one folder you can copy',
			'Hardware dashboard: CPU, RAM, GPU, VRAM, NVIDIA driver and CUDA',
			'Live server console, and llama-server stops when you close the app'
		]
	}
];
