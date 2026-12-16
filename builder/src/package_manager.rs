use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PackageManager {
    Npm,
    Pnpm,
    Yarn,
    Bun,
}

use PackageManager::*;

impl PackageManager {
    /// The lockfile says which one the project uses.
    pub fn detect(folder: &Path) -> Option<Self> {
        [
            ("pnpm-lock.yaml", Pnpm),
            ("yarn.lock", Yarn),
            ("bun.lock", Bun),
            ("bun.lockb", Bun),
            ("package-lock.json", Npm),
        ]
        .into_iter()
        .find(|(lockfile, _)| folder.join(lockfile).is_file())
        .map(|(_, pm)| pm)
    }

    /// On Windows all but bun are `.cmd` shims, which need the full name.
    pub fn program(self) -> &'static str {
        match (self, cfg!(windows)) {
            (Npm, true) => "npm.cmd",
            (Npm, false) => "npm",
            (Pnpm, true) => "pnpm.cmd",
            (Pnpm, false) => "pnpm",
            (Yarn, true) => "yarn.cmd",
            (Yarn, false) => "yarn",
            (Bun, _) => "bun",
        }
    }

    pub fn install_args(self) -> &'static [&'static str] {
        match self {
            Npm => &["ci"],
            Pnpm | Yarn | Bun => &["install", "--frozen-lockfile"],
        }
    }

    /// What goes before a project-local tool's name to run it.
    pub fn exec_args(self) -> &'static [&'static str] {
        match self {
            // `--no`: never download a missing tool.
            Npm => &["exec", "--no", "--"],
            Pnpm => &["exec"],
            Yarn | Bun => &["run"],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_from_lockfile() {
        let dir = std::env::temp_dir().join(format!("rfm-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(PackageManager::detect(&dir), None);
        std::fs::write(dir.join("package-lock.json"), "").unwrap();
        assert_eq!(PackageManager::detect(&dir), Some(Npm));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
