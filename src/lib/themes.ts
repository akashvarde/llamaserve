// Two color themes. Values live in src/routes/layout.css under [data-theme='<id>'].
export const THEMES = [
	{ id: 'dark', label: 'Peach dark' },
	{ id: 'light', label: 'Peach light' }
] as const;

export type ThemeId = (typeof THEMES)[number]['id'];

/** Sets <html data-theme="…">. Light is the default: only an explicit 'dark' gives dark. */
export function applyTheme(id: string): ThemeId {
	const theme: ThemeId = id === 'dark' ? 'dark' : 'light';
	document.documentElement.dataset.theme = theme;
	return theme;
}
