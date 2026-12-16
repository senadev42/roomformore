import type { Project, RunEvent, Settings, Step } from "./api";

const projects: Project[] = [
  {
    id: "roomformore",
    name: "roomformore",
    version: "0.1.0",
    branch: "main",
    path: "D:\\Era5\\roomformore",
    lastRun: {
      ok: true,
      artifact:
        "D:\\cargo-target\\installers\\roomformore_0.1.0_x64-setup.exe",
    },
  },
  {
    id: "build-fails",
    name: "build-fails",
    version: "1.2.0",
    branch: "main",
    path: "D:\\sample\\build-fails",
  },
  {
    id: "never-built",
    name: "never-built",
    version: "0.4.1",
    branch: "dev",
    path: "D:\\sample\\never-built",
  },
];

const crates =
  "proc-macro2 unicode-ident quote syn serde_core serde libc cfg-if memchr itoa bytes smallvec log windows-link windows-sys tokio http url uuid indexmap toml png ico tauri-utils webview2-com tao wry tauri-runtime tauri-runtime-wry tauri-codegen tauri-macros tauri tauri-plugin-opener".split(
    " ",
  );

const listeners = new Set<(event: RunEvent) => void>();
const emit = (event: RunEvent) => listeners.forEach((listen) => listen(event));
const cancelled = new Set<string>();
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
let runs = 0;

function script(project: Project): [Step, string[]][] {
  const fails = project.id === "build-fails";
  return [
    ["pull", ["git pull --ff-only", "Already up to date."]],
    [
      "install",
      ["npm ci", "added 28 packages, and audited 29 packages in 3s", "found 0 vulnerabilities"],
    ],
    [
      "build",
      [
        "tauri build --bundles nsis",
        "vite v8.4.4 building client environment for production...",
        "✓ built in 199ms",
        ...crates.map((crate) => `   Compiling ${crate}`),
        `   Compiling ${project.name} v${project.version} (${project.path}\\src-tauri)`,
        ...(fails
          ? [
              "error[E0425]: cannot find value `confg` in this scope",
              "  --> src\\lib.rs:14:22",
              "   |",
              "14 |     let window = open(confg);",
              "   |                       ^^^^^ help: a local variable exists: `config`",
              `error: could not compile \`${project.name}\` (lib) due to 1 previous error`,
            ]
          : ["    Finished `release` profile [optimized] target(s) in 2m 57s"]),
      ],
    ],
    ["collect", [`${project.name}_${project.version}_x64-setup.exe`]],
  ];
}

async function play(runId: string, project: Project) {
  for (const [step, lines] of script(project)) {
    emit({ type: "step", runId, step, status: "running" });
    for (const line of lines) {
      await wait(step === "build" ? 130 : 350);
      if (cancelled.has(runId)) return;
      emit({ type: "log", runId, line });
    }
    const failed = lines.some((line) => line.startsWith("error"));
    emit({ type: "step", runId, step, status: failed ? "failed" : "ok" });
    if (failed) return emit({ type: "done", runId, ok: false, artifacts: [] });
  }
  const file = `${project.name}_${project.version}_x64-setup.exe`;
  emit({
    type: "done",
    runId,
    ok: true,
    artifacts: [`${(await getSettings()).distRoot}\\${file}`],
  });
}

export const listProjects = async () => [...projects];

export async function addProject(path: string) {
  const name = path.split(/[\\/]/).filter(Boolean).pop() ?? path;
  const project = { id: path, name, version: "0.1.0", branch: "main", path };
  if (!projects.some((p) => p.id === path)) projects.push(project);
  return project;
}

export async function startBuild(projectId: string) {
  const project = projects.find((p) => p.id === projectId);
  if (!project) throw new Error(`Unknown project: ${projectId}`);
  const runId = `run-${++runs}`;
  void play(runId, project);
  return runId;
}

export async function cancelRun(runId: string) {
  cancelled.add(runId);
  emit({ type: "done", runId, ok: false, artifacts: [] });
}

export const openOutput = async (path: string) => console.info("open", path);

export async function getSettings(): Promise<Settings> {
  const defaults = { distRoot: "D:\\cargo-target\\installers", targetDir: "" };
  return { ...defaults, ...JSON.parse(localStorage.getItem("settings") ?? "{}") };
}

export async function saveSettings(settings: Settings) {
  localStorage.setItem("settings", JSON.stringify(settings));
}

export async function checkEnv() {
  await wait(600);
  return [
    "OS        Windows 10.0.19045 x86_64",
    "WebView2  159.0.4402.55",
    "MSVC      Visual Studio Build Tools 2022",
    "rustc     1.100.1",
    "cargo     1.100.1",
    "node      26.15.0",
    "npm       11.21.3",
  ].join("\n");
}

export function onRunEvent(listener: (event: RunEvent) => void) {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
