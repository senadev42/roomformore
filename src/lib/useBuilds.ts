import { useEffect, useReducer, useRef } from "react";
import { api, type Project, type RunEvent, type Step, type StepStatus } from "./api";

const MAX_LINES = 20_000;

export type Run = {
  status: "idle" | "running" | "ok" | "failed" | "stopped";
  steps: Partial<Record<Step, StepStatus>>;
  log: string[];
  artifact?: string;
};

type State = { runs: Record<string, Run>; activeId?: string };
type Action =
  | { type: "start"; projectId: string }
  | { type: "refused"; message: string }
  | RunEvent;

function reduce(state: State, action: Action): State {
  if (action.type === "start") {
    const run: Run = { status: "running", steps: {}, log: [] };
    return {
      runs: { ...state.runs, [action.projectId]: run },
      activeId: action.projectId,
    };
  }

  // One run at a time, so every event belongs to the active project.
  const { activeId } = state;
  if (!activeId) return state;
  const run = state.runs[activeId];
  const update = (changes: Partial<Run>, running = true): State => ({
    runs: { ...state.runs, [activeId]: { ...run, ...changes } },
    activeId: running ? activeId : undefined,
  });

  switch (action.type) {
    case "log":
      return update({ log: [...run.log, action.line].slice(-MAX_LINES) });
    case "step":
      return update({ steps: { ...run.steps, [action.step]: action.status } });
    case "refused":
      return update({ status: "failed", log: [action.message] }, false);
    case "done": {
      const failed = Object.values(run.steps).includes("failed");
      const status = action.ok ? "ok" : failed ? "failed" : "stopped";
      return update({ status, artifact: action.artifacts[0] }, false);
    }
  }
}

/** What to show for a project: this session's run, else how its last one ended. */
export function runOf(project: Project, runs: State["runs"]): Run {
  const last = project.lastRun;
  return (
    runs[project.id] ?? {
      status: last ? (last.ok ? "ok" : "failed") : "idle",
      steps: {},
      log: [],
      artifact: last?.artifact,
    }
  );
}

export function useBuilds() {
  const [state, dispatch] = useReducer(reduce, { runs: {} });
  const runId = useRef<Promise<string>>(undefined);

  useEffect(() => api.onRunEvent(dispatch), []);

  return {
    ...state,
    build(projectId: string) {
      dispatch({ type: "start", projectId });
      runId.current = api.startBuild(projectId);
      runId.current.catch((e) => dispatch({ type: "refused", message: String(e) }));
    },
    async cancel() {
      if (runId.current) await api.cancelRun(await runId.current);
    },
  };
}
