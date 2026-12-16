import { useCallback, useEffect, useState } from "react";
import { ProjectView } from "./components/ProjectView";
import { SettingsView } from "./components/SettingsView";
import { Sidebar } from "./components/Sidebar";
import { api, type Project } from "./lib/api";
import { runOf, useBuilds } from "./lib/useBuilds";
import "./theme.css";

export default function App() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [selectedId, setSelectedId] = useState<string>();
  const [settingsOpen, setSettingsOpen] = useState(false);
  const closeSettings = useCallback(() => setSettingsOpen(false), []);
  const { runs, activeId, build, cancel } = useBuilds();

  useEffect(() => {
    api.listProjects().then(setProjects);
  }, []);

  const selected = projects.find((p) => p.id === selectedId) ?? projects[0];

  function select(id: string) {
    setSelectedId(id);
    setSettingsOpen(false);
  }

  async function add(path: string) {
    const project = await api.addProject(path);
    setProjects(await api.listProjects());
    select(project.id);
  }

  return (
    <div className="window">
      <Sidebar
        projects={projects}
        selectedId={settingsOpen ? undefined : selected?.id}
        statusOf={(project) => runOf(project, runs).status}
        onSelect={select}
        onAdd={add}
      />
      {settingsOpen && <SettingsView onClose={closeSettings} />}
      {selected && !settingsOpen && (
        <ProjectView
          project={selected}
          run={runOf(selected, runs)}
          busy={activeId !== undefined}
          onBuild={() => build(selected.id)}
          onCancel={cancel}
          onOpenSettings={() => setSettingsOpen(true)}
        />
      )}
    </div>
  );
}
