import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

// Standard shadcn-svelte helper. `shadcn-svelte init` may overwrite this file,
// so app helpers live in helpers.ts instead.

/** Merge Tailwind classes, later ones win. */
export function cn(...inputs: ClassValue[]) {
	return twMerge(clsx(inputs));
}
