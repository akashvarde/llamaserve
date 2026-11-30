// Mirrors the Rust structs (serde camelCase). Keep in sync with src-tauri/src/*/mod.rs.

export type ServerSettings = { host: string; port: number; extraArgs: string };

/** Per-model launch options; saved in settings and in each preset. */
export type ModelOptions = {
	/** Vision projector path -> --mmproj. '' = off. */
	mmproj: string;
	/** --chat-template-file path. '' = template embedded in the GGUF. */
	templateFile: string;
};

export type RunSettings = ModelOptions & {
	ctxSize: number | null;
	gpu: boolean;
	extraArgs: string;
};

export type Settings = {
	runtimes: string[];
	activeRuntime: string | null;
	modelDirs: string[];
	favorites: string[];
	selectedModel: string | null;
	server: ServerSettings;
	run: RunSettings;
	theme: string;
	guideDismissed: boolean;
	launchedOnce: boolean;
	/** true = don't open the built-in chat when the server becomes ready. */
	noAutoOpenChat: boolean;
	/** Last launch that reached Ready; shown as the "Last launched" bar. */
	lastLaunch: LastLaunch | null;
};

export type Preset = ModelOptions & {
	id: string;
	name: string;
	model: string;
	ctxSize: number | null;
	gpu: boolean;
	extraArgs: string;
};

/** A preset without an id, plus the port: what the "Last launched" bar restores. */
export type LastLaunch = Omit<Preset, 'id'> & { port: number };

export type RuntimeInfo = {
	/** The saved runtime entry: a folder path, or a command name on PATH (`llama-server` / `llama`). */
	folder: string;
	source: 'folder' | 'path';
	exe: string | null;
	kind: 'llama-server' | 'llama-serve' | null;
	/** Build from `--version`, e.g. "b9204". */
	version: string | null;
};

export type ModelFile = {
	path: string;
	fileName: string;
	name: string;
	quant: string | null;
	sizeBytes: number;
	/** Embedded chat template: true/false, or null if the GGUF header couldn't be read. */
	chatTemplate: boolean | null;
	/** mmproj*.gguf files in the same folder. */
	mmprojCandidates: string[];
	dir: string;
};

export type RunRequest = ModelOptions & {
	runtimeFolder: string | null;
	model: string | null;
	host: string;
	port: number;
	serverExtraArgs: string;
	ctxSize: number | null;
	gpu: boolean;
	runExtraArgs: string;
};

export type PlanLine = { level: 'info' | 'ok' | 'warn' | 'error'; text: string };
export type RunPlan = { ok: boolean; command: string | null; lines: PlanLine[] };

export function defaultSettings(): Settings {
	return {
		runtimes: [],
		activeRuntime: null,
		modelDirs: [],
		favorites: [],
		selectedModel: null,
		server: { host: '127.0.0.1', port: 8080, extraArgs: '' },
		run: {
			ctxSize: null,
			gpu: true,
			extraArgs: '',
			mmproj: '',
			templateFile: ''
		},
		theme: 'light',
		guideDismissed: false,
		launchedOnce: false,
		lastLaunch: null,
		noAutoOpenChat: false
	};
}

// ---------- server process (src-tauri/src/process/mod.rs) ----------

export type ServerPhase = 'stopped' | 'starting' | 'loading' | 'ready' | 'exited';

export type ServerState = {
	phase: ServerPhase;
	pid: number | null;
	host: string | null;
	port: number | null;
	command: string | null;
	exitCode: number | null;
	startedAtMs: number | null;
};

export type LogLine = { stream: 'out' | 'err' | 'app'; line: string };

export type StartResult = { plan: RunPlan; state: ServerState; error: string | null };

export function stoppedState(): ServerState {
	return {
		phase: 'stopped',
		pid: null,
		host: null,
		port: null,
		command: null,
		exitCode: null,
		startedAtMs: null
	};
}

export const isRunning = (s: ServerState) =>
	s.phase === 'starting' || s.phase === 'loading' || s.phase === 'ready';
