# roomformore

A small Windows app that turns a Tauri v2 project, or a plain Vite app, into an installer in one click.

Built for the very personal context of I develop in WSL but want to build to Windows, using Windows' toolchain, and Tauri's cross-compatibility is... something.

## What it builds

- **Tauri v2 projects**: anything with `src-tauri/tauri.conf.json`. Built with the project's own Tauri CLI.
- **Plain Vite apps**: a `package.json` with a `build` script and an `index.html`, and no server of its own. The built site is wrapped in a small generated Tauri app, outside the project, so the project itself is never changed.

Each build runs four steps:

1. **Pull**: `git pull --ff-only`. Stops if the clone has uncommitted changes.
2. **Install**: with whichever package manager the lockfile belongs to (npm, pnpm, yarn or bun).
3. **Build**: `tauri build --bundles nsis`.
4. **Collect**: copies the new installer to `<installers>/<project>/<date-time>/`, so older builds are kept.

## Requirements

On Windows:

- [Git](https://git-scm.com/)
- [Node.js](https://nodejs.org/) (LTS) with npm
- [Rust](https://rustup.rs/) with the MSVC toolchain
- The [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/): Microsoft C++ Build Tools and WebView2 (already installed on Windows 10 and 11)

The project you build needs a lockfile and a git remote it can pull from. roomformore doesn't install toolchains but its settings page shows which of these it can find.

## Get started

Clone and build roomformore itself on Windows (not from a `\\wsl.localhost\...` path):

```powershell
git clone https://github.com/senadev42/roomformore.git
cd roomformore
npm install
npm run tauri build
```

The installer lands in `src-tauri\target\release\bundle\nsis\`. Install it, or run it without installing using `npm run tauri dev`.

Then, in the app:

1. Paste a project folder into **Add a folder…** at the bottom of the sidebar. Windows paths, "Copy as path" quotes and WSL paths like `/mnt/d/code/app` all work.
2. Select it and press **Build**. The log shows each step as it runs.
3. When it's done, press **Open folder** next to the installer's name.

Turn on **Quick** for test builds, it skips the slow final optimisation. Leave it off for anything you share.

### Settings

Under the gear:

- **Where should finished installers go?** Default: an `installers` folder inside Cargo's target folder.
- **Where should Cargo build?** Default: `CARGO_TARGET_DIR` if it's set, otherwise the project's own `src-tauri\target`.

Setting `CARGO_TARGET_DIR` to one shared folder (for example `D:\cargo-target`) makes builds of different projects reuse compiled dependencies.

## How long builds take

The first build compiles every Rust dependency, so it takes a few minutes. Later builds reuse them and take a fraction of that. Quick builds are much faster after the first one.
