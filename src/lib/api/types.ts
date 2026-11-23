// Mirrors the Rust structs (serde camelCase). Keep in sync with src-tauri/src/*/mod.rs.

export type ServerSettings = { host: string; port: number; extraArgs: string };
export type TemplateMode = 'model' | 'text' | 'file';

/** Per-model launch options; saved in settings and in each preset. */
export type ModelOptions = {
	/** Vision projector path -> --mmproj. '' = off. */
	mmproj: string;
	templateMode: TemplateMode;
	/** --chat-template value: built-in name (e.g. chatml) or full Jinja. */
	templateText: string;
	/** --chat-template-file path. */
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
};

export type Preset = ModelOptions & {
	id: string;
	name: string;
	model: string;
	ctxSize: number | null;
	gpu: boolean;
	extraArgs: string;
};

export type RuntimeInfo = {
	folder: string;
	exe: string | null;
	kind: 'llama-server' | 'llama-serve' | null;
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
			templateMode: 'model',
			templateText: '',
			templateFile: ''
		},
		theme: 'dark',
		guideDismissed: false,
		launchedOnce: false,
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
