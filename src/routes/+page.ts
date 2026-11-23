import { redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';

// "/" has no page of its own: start at step 1.
export function load() {
	redirect(307, resolve('/runtime'));
}
