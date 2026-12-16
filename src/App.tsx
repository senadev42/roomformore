import { useCallback, useEffect, useState } from "react";
import { Actions } from "./components/Actions";
import { ProjectView } from "./components/ProjectView";
import { SettingsView } from "./components/SettingsView";
import { Sidebar } from "./components/Sidebar";
import { api, type Project, type Settings } from "./lib/api";
import { runOf, useBuilds } from "./lib/useBuilds";
import "./theme.css";

const DEFAULTS: Settings = { distRoot: "", targetDir: "", quick: false };

export default function App() {
  const [projects, setProjects] = useState<Project[]>();
  const [selectedPath, setSelectedPath] = useState<string>();
  const [settings, setSettings] = useState(DEFAULTS);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const closeSettings = useCallback(() => setSettingsOpen(false), []);
  const { runs, activePath, build, cancel } = useBuilds();

  useEffect(() => {
    void api.getSettings().then(setSettings);
  }, []);

  // Again after each build: the pull can change a project's version.
  useEffect(() => {
    void api.listProjects().then(setProjects);
  }, [activePath]);

  const selected = projects?.find((p) => p.path === selectedPath) ?? projects?.[0];

  function select(path: string) {
    setSelectedPath(path);
    setSettingsOpen(false);
  }

  async function add(path: string) {
    const added = await api.addProject(path);
    setProjects(await api.listProjects());
    select(added);
  }

  async function remove(path: string) {
    await api.removeProject(path);
    setProjects(await api.listProjects());
  }

  function changeSettings(next: Settings) {
    setSettings(next);
    void api.saveSettings(next);
  }

  function page() {
    if (settingsOpen) {
      return (
        <SettingsView settings={settings} onChange={changeSettings} onClose={closeSettings} />
      );
    }
    if (selected) {
      return (
        <ProjectView
          project={selected}
          run={runOf(selected, runs)}
          busy={activePath !== undefined}
          quick={settings.quick}
          onQuickChange={(quick) => changeSettings({ ...settings, quick })}
          onBuild={() => build(selected.path)}
          onCancel={cancel}
          onOpenSettings={() => setSettingsOpen(true)}
        />
      );
    }
    return (
      <main className="page">
        <div className="page-body">{projects && "Add a Tauri or Vite project's folder to start."}</div>
        <Actions settingsOpen={false} onToggleSettings={() => setSettingsOpen(true)}>
          {null}
        </Actions>
      </main>
    );
  }

  return (
    <div className="window">
      <Sidebar
        projects={projects ?? []}
        selectedPath={settingsOpen ? undefined : selected?.path}
        statusOf={(project) => runOf(project, runs).status}
        onSelect={select}
        onAdd={add}
        onRemove={remove}
      />
      {page()}
    </div>
  );
}
