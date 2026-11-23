// Two color themes. Values live in src/routes/layout.css under [data-theme='<id>'].
export const THEMES = [
	{ id: 'dark', label: 'Peach dark' },
	{ id: 'light', label: 'Peach light' }
] as const;

export type ThemeId = (typeof THEMES)[number]['id'];

/** Sets <html data-theme="…">. Unknown or old ids fall back to dark. Returns the applied id. */
export function applyTheme(id: string): ThemeId {
	const theme: ThemeId = id === 'light' || id === 'peach' ? 'light' : 'dark';
	document.documentElement.dataset.theme = theme;
	return theme;
}
