import { useState } from "react";
import type { Project } from "../lib/api";
import type { Run } from "../lib/useBuilds";

const STATUS_LABEL: Record<Run["status"], string> = {
  idle: "Not built yet",
  running: "Building",
  ok: "Last build worked",
  failed: "Last build failed",
  stopped: "Last build was cancelled",
};

type Props = {
  projects: Project[];
  selectedPath?: string;
  statusOf: (project: Project) => Run["status"];
  onSelect: (path: string) => void;
  onAdd: (path: string) => Promise<void>;
  onRemove: (path: string) => void;
};

export function Sidebar(props: Props) {
  const { projects, selectedPath, statusOf, onSelect, onAdd, onRemove } = props;
  const [problem, setProblem] = useState("");

  return (
    <nav className="sidebar" aria-label="Projects">
      <ul className="project-list">
        {projects.map((project) => {
          const status = statusOf(project);
          return (
            <li key={project.path} className="project-row">
              <button
                className="project-item"
                aria-current={project.path === selectedPath || undefined}
                title={STATUS_LABEL[status]}
                onClick={() => onSelect(project.path)}
              >
                <span className="status-dot" data-status={status} />
                <span className="project-item-name">{project.name}</span>
                <span className="visually-hidden">{STATUS_LABEL[status]}</span>
              </button>
              <button
                className="remove-button"
                aria-label={`Remove ${project.name} from the list`}
                title="Remove from this list (keeps the folder)"
                disabled={status === "running"}
                onClick={() => onRemove(project.path)}
              >
                ×
              </button>
            </li>
          );
        })}
      </ul>
      <form
        className="add-project"
        onSubmit={(event) => {
          event.preventDefault();
          const form = event.currentTarget;
          const path = String(new FormData(form).get("path")).trim();
          if (!path) return;
          onAdd(path).then(
            () => form.reset(),
            (e) => setProblem(String(e)),
          );
        }}
      >
        {problem && <p role="alert">{problem}</p>}
        <input
          name="path"
          aria-label="Add a project folder"
          placeholder="Add a folder…"
          autoComplete="off"
          spellCheck={false}
          onChange={() => setProblem("")}
        />
      </form>
    </nav>
  );
}
