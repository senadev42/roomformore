import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Mirrors the Rust types in src-tauri/src and builder/src.

export const STEPS = ["pull", "install", "build", "collect"] as const;
export type Step = (typeof STEPS)[number];
export type StepStatus = "running" | "ok" | "failed";

export type Project = {
  /** Its folder, which is also what identifies it. */
  path: string;
  name: string;
  version: string;
  branch: string;
  lastRun: { ok: boolean; artifact: string | null } | null;
};

/** An empty folder means "use the default". */
export type Settings = {
  distRoot: string;
  targetDir: string;
  quick: boolean;
};

export type RunEvent =
  | { type: "log"; line: string }
  | { type: "step"; step: Step; status: StepStatus }
  | { type: "done"; ok: boolean; artifact: string | null; error: string | null };

export type Tool = [name: string, version: string | null];

export const api = {
  listProjects: () => invoke<Project[]>("list_projects"),
  /** Returns the path it was saved under. */
  addProject: (path: string) => invoke<string>("add_project", { path }),
  removeProject: (path: string) => invoke<void>("remove_project", { path }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  startBuild: (path: string) => invoke<void>("start_build", { path }),
  cancelBuild: () => invoke<void>("cancel_build"),
  checkEnv: () => invoke<Tool[]>("check_env"),
  showInstaller: (path: string) => invoke<void>("show_installer", { path }),

  /** Returns a function that stops listening. */
  onRunEvent(listener: (event: RunEvent) => void) {
    const unlisten = listen<RunEvent>("run", (event) => listener(event.payload));
    return () => void unlisten.then((stop) => stop());
  },
};
