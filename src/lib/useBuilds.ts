import { useEffect, useReducer } from "react";
import { api, type Project, type RunEvent, type Step, type StepStatus } from "./api";

const MAX_LINES = 20_000;

export type Run = {
  status: "idle" | "running" | "ok" | "failed" | "stopped";
  steps: Partial<Record<Step, StepStatus>>;
  log: string[];
  artifact?: string | null;
};

/** Runs are kept per project, by its path. */
type State = { runs: Record<string, Run>; activePath?: string };
type Action =
  | { type: "start"; path: string }
  | RunEvent;

function reduce(state: State, action: Action): State {
  if (action.type === "start") {
    const run: Run = { status: "running", steps: {}, log: [] };
    return {
      runs: { ...state.runs, [action.path]: run },
      activePath: action.path,
    };
  }

  // One run at a time, so every event belongs to the active project.
  const { activePath } = state;
  if (!activePath) return state;
  const run = state.runs[activePath];
  const update = (changes: Partial<Run>, running = true): State => ({
    runs: { ...state.runs, [activePath]: { ...run, ...changes } },
    activePath: running ? activePath : undefined,
  });

  switch (action.type) {
    case "log":
      return update({ log: [...run.log, action.line].slice(-MAX_LINES) });
    case "step":
      return update({ steps: { ...run.steps, [action.step]: action.status } });
    case "done": {
      const status = action.ok ? "ok" : action.error ? "failed" : "stopped";
      const log = action.error ? [...run.log, "", action.error] : run.log;
      return update({ status, log, artifact: action.artifact }, false);
    }
  }
}

/** What to show for a project: this session's run, else how its last one ended. */
export function runOf(project: Project, runs: State["runs"]): Run {
  const last = project.lastRun;
  return (
    runs[project.path] ?? {
      status: last ? (last.ok ? "ok" : "failed") : "idle",
      steps: {},
      log: [],
      artifact: last?.artifact,
    }
  );
}

export function useBuilds() {
  const [state, dispatch] = useReducer(reduce, { runs: {} });

  useEffect(() => api.onRunEvent(dispatch), []);

  return {
    ...state,
    build(path: string) {
      dispatch({ type: "start", path });
      api.startBuild(path).catch((e) =>
        dispatch({ type: "done", ok: false, artifact: null, error: String(e) }),
      );
    },
    cancel: api.cancelBuild,
  };
}
