import { useEffect, useState } from "react";
import { api, type Settings } from "../lib/api";
import { Actions } from "./Actions";

const PAGES = ["Settings", "Help"] as const;

export function SettingsView({ onClose }: { onClose: () => void }) {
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
        {page === "Settings" ? <SettingsPage /> : <HelpPage />}
      </div>
      <Actions settingsOpen onToggleSettings={onClose}>
        <button className="main-button done-button" onClick={onClose}>
          Done
        </button>
      </Actions>
    </main>
  );
}

function SettingsPage() {
  const [settings, setSettings] = useState<Settings>();

  useEffect(() => {
    api.getSettings().then(setSettings);
  }, []);

  if (!settings) return null;

  function change(changes: Partial<Settings>) {
    const next = { ...settings!, ...changes };
    setSettings(next);
    void api.saveSettings(next);
  }

  return (
    <>
      <label className="field">
        Where should finished installers go?
        <input
          value={settings.distRoot}
          spellCheck={false}
          onChange={(event) => change({ distRoot: event.target.value })}
        />
      </label>
      <label className="field">
        Where should Cargo build?
        <input
          value={settings.targetDir}
          placeholder="CARGO_TARGET_DIR, or the project's own folder"
          spellCheck={false}
          onChange={(event) => change({ targetDir: event.target.value })}
        />
      </label>
      <Environment />
    </>
  );
}

function Environment() {
  const [report, setReport] = useState<string>();

  function check() {
    setReport(undefined);
    api.checkEnv().then(setReport, (e) => setReport(String(e)));
  }

  useEffect(check, []);

  return (
    <section className="field">
      <div className="environment-header">
        <h2>What's installed</h2>
        <button className="link-button" disabled={!report} onClick={check}>
          Check again
        </button>
      </div>
      <pre className="environment-report">{report ?? "Checking…"}</pre>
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

      <dt>Can I build from a terminal?</dt>
      <dd>
        <code>rfm build D:\path\to\project</code>
      </dd>
    </dl>
  );
}
