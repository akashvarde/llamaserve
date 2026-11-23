/** Bytes → "15.9 GB" (binary units, the way Windows Task Manager shows them). */
export function formatBytes(bytes: number | null | undefined): string | null {
	if (bytes == null || !Number.isFinite(bytes) || bytes <= 0) return null;
	const gb = bytes / 1024 ** 3;
	return gb >= 1 ? `${gb.toFixed(1)} GB` : `${(bytes / 1024 ** 2).toFixed(0)} MB`;
}
