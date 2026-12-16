import * as mock from "./mock";

export const STEPS = ["pull", "install", "build", "collect"] as const;
export type Step = (typeof STEPS)[number];
export type StepStatus = "running" | "ok" | "failed";

export type Project = {
  id: string;
  name: string;
  version: string;
  branch: string;
  path: string;
  lastRun?: { ok: boolean; artifact?: string };
};

export type Settings = {
  distRoot: string;
  /** Empty means: leave it to CARGO_TARGET_DIR or the project. */
  targetDir: string;
};

export type RunEvent =
  | { type: "log"; runId: string; line: string }
  | { type: "step"; runId: string; step: Step; status: StepStatus }
  | { type: "done"; runId: string; ok: boolean; artifacts: string[] };

export type Api = {
  listProjects(): Promise<Project[]>;
  addProject(path: string): Promise<Project>;
  startBuild(projectId: string): Promise<string>;
  cancelRun(runId: string): Promise<void>;
  openOutput(path: string): Promise<void>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<void>;
  checkEnv(): Promise<string>;
  /** Returns a function that stops listening. */
  onRunEvent(listener: (event: RunEvent) => void): () => void;
};

// Simulated until the Rust commands exist; then this becomes invoke()/listen().
export const api: Api = mock;
