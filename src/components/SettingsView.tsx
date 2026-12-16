import { useEffect, useState } from "react";
import { api, type Settings, type Tool } from "../lib/api";
import { Actions } from "./Actions";

const PAGES = ["Settings", "Help"] as const;

type Props = {
  settings: Settings;
  onChange: (settings: Settings) => void;
  onClose: () => void;
};

export function SettingsView({ settings, onChange, onClose }: Props) {
  const [page, setPage] = useState<(typeof PAGES)[number]>("Settings");

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <main className="page">
      <nav className="page-tabs" aria-label="Settings and help">
        {PAGES.map((name) => (
          <button
            key={name}
            aria-current={name === page ? "page" : undefined}
            onClick={() => setPage(name)}
          >
            {name}
          </button>
        ))}
      </nav>
      <div className="page-body" key={page}>
        {page === "Settings" ? <SettingsPage settings={settings} onChange={onChange} /> : <HelpPage />}
      </div>
      <Actions settingsOpen onToggleSettings={onClose}>
        <button className="main-button done-button" onClick={onClose}>
          Done
        </button>
      </Actions>
    </main>
  );
}

function SettingsPage({ settings, onChange }: Pick<Props, "settings" | "onChange">) {
  return (
    <>
      <label className="field">
        Where should finished installers go?
        <input
          value={settings.distRoot}
          placeholder="An installers folder where Cargo builds"
          spellCheck={false}
          onChange={(event) => onChange({ ...settings, distRoot: event.target.value })}
        />
      </label>
      <label className="field">
        Where should Cargo build?
        <input
          value={settings.targetDir}
          placeholder="CARGO_TARGET_DIR, or the project's own folder"
          spellCheck={false}
          onChange={(event) => onChange({ ...settings, targetDir: event.target.value })}
        />
      </label>
      <BuildTools />
    </>
  );
}

function BuildTools() {
  const [tools, setTools] = useState<Tool[]>();

  function check() {
    setTools(undefined);
    void api.checkEnv().then(setTools);
  }

  useEffect(check, []);

  return (
    <section className="field">
      <div className="tools-header">
        <h2>What's installed</h2>
        <button className="link-button" disabled={!tools} onClick={check}>
          Check again
        </button>
      </div>
      <dl className="tools">
        {tools?.map(([name, version]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{version ?? "Not found"}</dd>
          </div>
        )) ?? "Checking…"}
      </dl>
    </section>
  );
}

function HelpPage() {
  return (
    <dl className="help">
      <dt>What does Build do?</dt>
      <dd>
        Pulls the latest commits, installs packages, builds the installer, then puts it in your
        installers folder.
      </dd>

      <dt>My latest changes aren't in the build</dt>
      <dd>Only pushed commits are built. Push them, then build again.</dd>

      <dt>It says there are uncommitted changes</dt>
      <dd>
        Files were edited in the Windows clone. Commit or undo them there. It's easiest to do all
        your editing in WSL.
      </dd>

      <dt>Why is the first build slow?</dt>
      <dd>Every Rust dependency is compiled once. Later builds reuse them.</dd>

      <dt>What does Quick do?</dt>
      <dd>
        Skips the slow final optimisation. Use it for testing, and turn it off for anything you
        share. The first quick build is still slow.
      </dd>

      <dt>Can it build a plain web app?</dt>
      <dd>
        Yes, any Vite app that doesn't need its own server. It's wrapped in a small native window,
        and the project itself isn't changed.
      </dd>

      <dt>Can I build from a terminal?</dt>
      <dd>
        <code>rfm build D:\path\to\project</code>
      </dd>
    </dl>
  );
}
