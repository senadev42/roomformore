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
  selectedId?: string;
  statusOf: (project: Project) => Run["status"];
  onSelect: (id: string) => void;
  onAdd: (path: string) => void;
};

export function Sidebar({ projects, selectedId, statusOf, onSelect, onAdd }: Props) {
  return (
    <nav className="sidebar" aria-label="Projects">
      <ul className="project-list">
        {projects.map((project) => {
          const status = statusOf(project);
          return (
            <li key={project.id}>
              <button
                className="project-item"
                aria-current={project.id === selectedId || undefined}
                title={STATUS_LABEL[status]}
                onClick={() => onSelect(project.id)}
              >
                <span className="status-dot" data-status={status} />
                <span className="project-item-name">{project.name}</span>
                <span className="visually-hidden">{STATUS_LABEL[status]}</span>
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
          onAdd(path);
          form.reset();
        }}
      >
        <input
          name="path"
          aria-label="Add a project folder"
          placeholder="Add a folder…"
          autoComplete="off"
          spellCheck={false}
        />
      </form>
    </nav>
  );
}
