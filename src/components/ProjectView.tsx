import { api, STEPS, type Project } from "../lib/api";
import type { Run } from "../lib/useBuilds";
import { Actions } from "./Actions";
import { Log } from "./Log";

type Props = {
  project: Project;
  run: Run;
  /** Another project can be the one that's building. */
  busy: boolean;
  onBuild: () => void;
  onCancel: () => void;
  onOpenSettings: () => void;
};

export function ProjectView(props: Props) {
  const { project, run, busy, onBuild, onCancel, onOpenSettings } = props;

  return (
    <main className="page">
      <header className="project-header">
        <h1>{project.name}</h1>
        <span>{project.version}</span>
        <span>{project.branch}</span>
        <span className="project-path" title={project.path}>
          {project.path}
        </span>
      </header>

      <ol className="steps">
        {STEPS.map((step) => {
          const status = run.steps[step];
          const stopped = status === "running" && run.status === "stopped";
          return (
            <li key={step} data-status={stopped ? "stopped" : status}>
              {step}
              {status && (
                <span className="visually-hidden">{stopped ? "cancelled" : status}</span>
              )}
            </li>
          );
        })}
      </ol>

      <Log key={project.id} lines={run.log} />

      <Actions
        aside={<Outcome run={run} onCancel={onCancel} />}
        settingsOpen={false}
        onToggleSettings={onOpenSettings}
      >
        <button className="main-button build-button" disabled={busy} onClick={onBuild}>
          Build
        </button>
      </Actions>
    </main>
  );
}

/** Cancel while running, then how it went, in the same spot. */
function Outcome({ run, onCancel }: { run: Run; onCancel: () => void }) {
  const { artifact } = run;
  if (run.status === "running") {
    return (
      <button className="cancel-button" onClick={onCancel}>
        Cancel
      </button>
    );
  }
  if (run.status === "ok" && artifact) {
    return (
      <p className="outcome">
        <span className="outcome-file">{artifact.split("\\").pop()}</span>
        <button className="link-button" onClick={() => api.openOutput(artifact)}>
          Open folder
        </button>
      </p>
    );
  }
  const failedStep = STEPS.find((step) => run.steps[step] === "failed");
  const message = {
    failed: failedStep ? `Stopped at ${failedStep}` : "Couldn't build",
    stopped: "Cancelled",
    ok: "",
    idle: "",
  }[run.status];
  return <p className="outcome">{message}</p>;
}
