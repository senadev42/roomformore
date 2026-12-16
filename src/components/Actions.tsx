import type { ReactNode } from "react";

type Props = {
  /** The quiet end of the row. */
  aside?: ReactNode;
  /** Ends with the main button. Its slot keeps its width, so the gear never moves. */
  children: ReactNode;
  settingsOpen: boolean;
  onToggleSettings: () => void;
};

/** The bottom row, the same on every page. */
export function Actions({ aside, children, settingsOpen, onToggleSettings }: Props) {
  return (
    <footer className="actions">
      <div className="actions-aside">{aside}</div>
      <button
        className="gear-button"
        aria-label="Settings and help"
        title="Settings and help"
        aria-pressed={settingsOpen}
        onClick={onToggleSettings}
      >
        <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
          <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
          <circle cx="12" cy="12" r="3" />
        </svg>
      </button>
      <div className="actions-main">{children}</div>
    </footer>
  );
}
