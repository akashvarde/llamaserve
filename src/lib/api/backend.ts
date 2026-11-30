// Typed wrappers around the Rust commands (src-tauri/src/commands/mod.rs).
// Rule: pages and stores call these, never `invoke` directly.
// Reads never throw: they return a safe fallback and log the error.
// Writes (save*) throw, so the caller can show "save failed".
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import {
	defaultSettings,
	stoppedState,
	type LogLine,
	type ModelFile,
	type Preset,
	type RunPlan,
	type RunRequest,
	type RuntimeInfo,
	type ServerState,
	type Settings,
	type StartResult
} from './types.js';

async function safe<T>(cmd: string, args: Record<string, unknown>, fallback: T): Promise<T> {
	try {
		return await invoke<T>(cmd, args);
	} catch (err) {
		console.error(`${cmd} failed:`, err);
		return fallback;
	}
}

export const loadSettings = () => safe<Settings>('load_settings', {}, defaultSettings());
export const loadPresets = () => safe<Preset[]>('load_presets', {}, []);
export const getDataDir = () => safe<string>('get_data_dir', {}, '');

/** Opens the data folder in Explorer / Finder. */
export async function openDataDir(): Promise<void> {
	try {
		await invoke<void>('open_data_dir');
	} catch (err) {
		console.error('could not open data folder:', err);
	}
}

/** 'windows' | 'macos' | 'linux'; '' in a plain browser (npm run dev). */
export const getPlatform = () => safe<string>('get_platform', {}, '');

export const saveSettings = (settings: Settings) => invoke<void>('save_settings', { settings });
export const savePresets = (presets: Preset[]) => invoke<void>('save_presets', { presets });

export const inspectRuntime = (folder: string) =>
	safe<RuntimeInfo>(
		'inspect_runtime',
		{ folder },
		{ folder, source: 'folder', exe: null, kind: null, version: null }
	);

/** `llama-server` / `llama` commands that already run on this PC (on PATH). */
export const findInstalledRuntimes = () => safe<RuntimeInfo[]>('find_installed_runtimes', {}, []);

export const scanModels = (dirs: string[]) => safe<ModelFile[]>('scan_models', { dirs }, []);

export const planRun = (request: RunRequest) =>
	safe<RunPlan>(
		'plan_run',
		{ request },
		{
			ok: false,
			command: null,
			lines: [{ level: 'error', text: 'Could not reach the backend.' }]
		}
	);

/** Opens a URL in the default browser. Never throws. */
export async function openExternal(url: string): Promise<void> {
	try {
		await openUrl(url);
	} catch (err) {
		console.error('could not open browser:', err);
	}
}

/** Native file picker. Returns null if cancelled or unavailable. */
export async function pickFile(
	title: string,
	filters: { name: string; extensions: string[] }[]
): Promise<string | null> {
	try {
		const picked = await open({ directory: false, multiple: false, title, filters });
		return typeof picked === 'string' ? picked : null;
	} catch (err) {
		console.error('file picker failed:', err);
		return null;
	}
}

/** Native folder picker. Returns null if cancelled or unavailable. */
export async function pickFolder(title: string): Promise<string | null> {
	try {
		const picked = await open({ directory: true, multiple: false, title });
		return typeof picked === 'string' ? picked : null;
	} catch (err) {
		console.error('folder picker failed:', err);
		return null;
	}
}

// ---------- server process ----------

export async function startServer(request: RunRequest): Promise<StartResult> {
	try {
		return await invoke<StartResult>('start_server', { request });
	} catch (err) {
		return {
			plan: { ok: false, command: null, lines: [] },
			state: stoppedState(),
			error: `Could not reach the backend: ${String(err)}`
		};
	}
}

export const stopServer = () => safe<ServerState>('stop_server', {}, stoppedState());
export const getServerState = () => safe<ServerState>('get_server_state', {}, stoppedState());

/** Live events from the Rust process manager. Returns an unsubscribe function. */
export async function onServerEvents(handlers: {
	log: (line: LogLine) => void;
	state: (state: ServerState) => void;
}): Promise<UnlistenFn> {
	try {
		const offLog = await listen<LogLine>('server-log', (e) => handlers.log(e.payload));
		const offState = await listen<ServerState>('server-state', (e) => handlers.state(e.payload));
		return () => {
			offLog();
			offState();
		};
	} catch (err) {
		console.error('event listen failed:', err);
		return () => {};
	}
}
