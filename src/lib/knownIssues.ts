// "Known issues" in the Help panel. Plain language for users: what happens, and what to do about it.
// Remove an entry when it is fixed (and mention the fix in whatsNew.ts).
export type KnownIssue = { title: string; detail: string };

export const KNOWN_ISSUES: KnownIssue[] = [
	{
		title: 'Only NVIDIA graphics cards are detected',
		detail:
			'The hardware bar can only read NVIDIA cards right now. If you have an AMD or Intel graphics card, it shows "Not detected" even though llama.cpp may still be able to use it. Support for AMD and Intel is planned.'
	},
	{
		title: 'GPU starts off when no NVIDIA card is found',
		detail:
			'Because of the point above, llamaserve turns the GPU switch off by default on PCs without an NVIDIA card, until you launch for the first time (after that, your own choice is kept). This is the right choice for laptops with integrated graphics, which run slower with the GPU on. If you have a separate AMD or Intel graphics card, turn the GPU switch on yourself in the Launch tab.'
	},
	{
		title: 'You can’t see whether llama.cpp is really using your GPU',
		detail:
			'llamaserve does not yet show whether your llama.cpp build uses CUDA, Vulkan or only the CPU. A common trap: the CUDA build of llama.cpp needs the extra "cudart" files in the same folder. Without them it quietly runs on the CPU, which is much slower. If a model feels slow, check that you downloaded both files.'
	},
	{
		title: 'A wrong vision file (mmproj) is only caught at launch',
		detail:
			'llamaserve checks that the mmproj file exists, but not that it belongs to the model you picked. If they don’t match (for example the E2B model with the E4B mmproj), llama-server stops right after starting. The console then shows the error. Pick the mmproj from the same model folder.'
	},
	{
		title: 'Speculative-decoding files show up as models',
		detail:
			'Some model folders include extra helper files whose names start with "mtp-". They appear in the model list, but they are not chat models on their own. Choose the main model file instead.'
	},
	{
		title: 'No live CPU, GPU or memory graphs yet',
		detail:
			'While a model runs you can see the server console, but not how much CPU, GPU or memory it is using. Use Task Manager for that for now.'
	},
	{
		title: 'Windows: the program is not code-signed yet',
		detail:
			'When you run the installer, Windows may show "Windows protected your PC". Click "More info", then "Run anyway". Every release is built automatically from the public source code on GitHub.'
	},
	{
		title: 'Windows 11: no snap layout menu on the maximize button',
		detail:
			'Hovering over the maximize button does not show the Windows 11 snap layout menu. Snapping still works with the Windows key plus the arrow keys, or by dragging the window to the edge of the screen.'
	},
	{
		title: 'macOS and Linux are not released yet',
		detail:
			'Only Windows builds are available for now. If you build llamaserve on macOS or Linux yourself, please tell us what works and what doesn’t. On Linux, if the app crashes, llama-server may keep running in the background until you close it.'
	}
];
