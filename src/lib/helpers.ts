/** Last path segment, works with \ and / separators. */
export function baseName(path: string): string {
	return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

/** Shared look for text/number inputs, selects and textareas. */
export const inputClass =
	'w-full rounded-md border bg-background px-3 py-2 text-sm placeholder:text-muted-foreground/60 focus-visible:border-ring focus-visible:ring-1 focus-visible:ring-ring focus-visible:outline-none';
