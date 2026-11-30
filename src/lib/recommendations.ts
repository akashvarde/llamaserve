// Starter GGUFs shown in the setup guide. Links go to the Hugging Face model page
// (where all quant files are listed), never to a direct download.
// Edit this list to change the suggestions; nothing else depends on it.
import type { HardwareInfo } from '#lib/api/hardware.js';

export type Recommendation = {
	/** Shown in the "Your machine" column. */
	hardware: string;
	/** Model name shown to the user. */
	model: string;
	/** Hugging Face model pages (repo ids), opened as https://huggingface.co/<repo>. */
	links: { label: string; repo: string }[];
	note?: string;
	/** Rough fit test used to highlight the row that matches this PC. */
	fits: (hw: { ramGb: number; vramGb: number }) => boolean;
};

export const RECOMMENDATIONS: Recommendation[] = [
	{
		hardware: '8 GB RAM · CPU only',
		model: 'Qwen3.5 2B',
		links: [{ label: 'Hugging Face', repo: 'unsloth/Qwen3.5-2B-GGUF' }],
		note: 'Smallest, runs on almost anything',
		fits: ({ ramGb, vramGb }) => vramGb < 6 && ramGb < 12
	},
	{
		hardware: '16 GB RAM · CPU only',
		model: 'Gemma 4 E2B or E4B',
		links: [
			{ label: 'E2B', repo: 'unsloth/gemma-4-E2B-it-GGUF' },
			{ label: 'E4B', repo: 'unsloth/gemma-4-E4B-it-GGUF' }
		],
		note: 'E2B is faster, E4B is smarter',
		fits: ({ ramGb, vramGb }) => vramGb < 6 && ramGb >= 12
	},
	{
		hardware: '8 GB VRAM · GPU',
		model: 'Gemma 4 E4B',
		links: [{ label: 'Hugging Face', repo: 'unsloth/gemma-4-E4B-it-GGUF' }],
		fits: ({ vramGb }) => vramGb >= 6 && vramGb < 12
	},
	{
		hardware: '12–16 GB VRAM · GPU',
		model: 'Gemma 4 12B',
		links: [{ label: 'Hugging Face', repo: 'unsloth/gemma-4-12B-it-GGUF' }],
		fits: ({ vramGb }) => vramGb >= 12
	}
];

export function hfUrl(repo: string): string {
	return `https://huggingface.co/${repo}`;
}

const GB = 1024 ** 3;

/** Index of the row that matches this machine, or -1 when unknown. */
export function matchingRow(hw: HardwareInfo | null): number {
	if (!hw) return -1;
	const ramGb = (hw.ramTotalBytes ?? 0) / GB;
	const vramGb = Math.max(0, ...hw.gpus.map((g) => (g.vramTotalBytes ?? 0) / GB));
	if (ramGb === 0 && vramGb === 0) return -1;
	return RECOMMENDATIONS.findIndex((r) => r.fits({ ramGb, vramGb }));
}
