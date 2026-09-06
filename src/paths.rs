//! Where evChat keeps its files.
//!
//! Configuration, session state, and caches use separate standard platform
//! directories. Clearing a cache does not remove device keys.

use std::path::PathBuf;

use directories::ProjectDirs;

/// A reverse-DNS application identity: (qualifier, organization, application).
type Identity = (&'static str, &'static str, &'static str);

#[derive(Clone, Debug)]
pub struct AppDirs {
    pub config: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
}

impl AppDirs {
    /// Reverse-DNS identity of the current directories, as
    /// (qualifier, organization, application).
    ///
    /// Only `application` reaches the path on Linux, where it is lowercased;
    /// macOS joins all three with dots into a bundle id, and Windows nests
    /// the application under the organization.
    const IDENTITY: Identity = ("io.github", "eduardoverae", "evchat");

    /// Identities *this* app has used, newest first. `discover` adopts the
    /// data of the first one that still exists, so a chain of renames
    /// migrates in one step instead of stranding anyone who skipped a
    /// release. The whole triple is stored, not just the application name,
    /// because the organization component decides the path on macOS and
    /// Windows too.
    ///
    /// Only identities evChat itself has published belong here. `adopt` moves
    /// directories rather than copying them, so listing the upstream
    /// FastsApp identity would make installing evChat steal a co-installed
    /// FastsApp's session keys and unlink its phone. Inheriting a fork's
    /// history is not the same as inheriting its data.
    const PREVIOUS_IDENTITIES: &'static [Identity] = &[("me", "paolino", "evchat")];

    pub fn discover() -> Self {
        let dirs = match Self::of(Self::IDENTITY) {
            Some(dirs) => dirs,
            None => {
                let fallback = std::env::current_dir().unwrap_or_default();
                Self {
                    config: fallback.join("evchat-config"),
                    state: fallback.join("evchat-state"),
                    cache: fallback.join("evchat-cache"),
                }
            }
        };
        dirs.adopt_previous_identities();
        dirs
    }

    /// Standard platform directories for one identity.
    fn of((qualifier, organization, application): Identity) -> Option<Self> {
        let project = ProjectDirs::from(qualifier, organization, application)?;
        Some(Self {
            config: project.config_dir().to_path_buf(),
            state: project
                .state_dir()
                .map(|path| path.to_path_buf())
                .unwrap_or_else(|| project.data_local_dir().to_path_buf()),
            cache: project.cache_dir().to_path_buf(),
        })
    }

    /// Moves data from an earlier name once, preserving the link.
    ///
    /// Renaming the directories without this would look exactly like a fresh
    /// install: the device keys, the message archive, and the settings all
    /// live under the old name, so the user would be asked to link their
    /// phone again and would find an empty history.
    ///
    /// Each destination is only taken when it does not already exist, so a
    /// half-finished move never overwrites newer data, and the newest
    /// previous name wins.
    fn adopt_previous_identities(&self) {
        for identity in Self::PREVIOUS_IDENTITIES {
            let Some(old) = Self::of(*identity) else {
                continue;
            };
            self.adopt(&old);
        }
    }

    fn adopt(&self, old: &Self) {
        for (from, to) in [
            (&old.config, &self.config),
            (&old.state, &self.state),
            (&old.cache, &self.cache),
        ] {
            if from == to {
                continue;
            }
            if from.is_dir() && !to.exists() {
                if let Some(parent) = to.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match std::fs::rename(from, to) {
                    Ok(()) => eprintln!("moved {} to {}", from.display(), to.display()),
                    Err(error) => eprintln!(
                        "could not move {} to {}: {error}",
                        from.display(),
                        to.display()
                    ),
                }
            }
        }
    }

    /// Places all data under one directory for tests and temporary runs.
    pub fn under(root: &std::path::Path) -> Self {
        Self {
            config: root.join("config"),
            state: root.join("state"),
            cache: root.join("cache"),
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config.join("settings.json")
    }

    /// whatsapp-rust device identity, Signal sessions, and state keys.
    /// Deleting this database unlinks the computer.
    pub fn session_db(&self) -> PathBuf {
        self.state.join("session.db")
    }

    /// Local message archive.
    pub fn archive_db(&self) -> PathBuf {
        self.state.join("archive.db")
    }

    /// Current-run log, replaced at startup.
    pub fn log_file(&self) -> PathBuf {
        self.state.join("evchat.log")
    }

    /// Panic log written before process exit.
    pub fn panic_log(&self) -> PathBuf {
        self.state.join("panic.log")
    }

    /// Downloaded attachments keyed by message id.
    pub fn media_cache_dir(&self) -> PathBuf {
        self.cache.join("media")
    }

    /// Profile pictures keyed by chat.
    pub fn avatar_cache_dir(&self) -> PathBuf {
        self.cache.join("avatars")
    }

    /// Recent phone stickers keyed by file hash.
    pub fn sticker_cache_dir(&self) -> PathBuf {
        self.cache.join("stickers")
    }

    /// Saved stickers keyed by content hash. These are user data, not cache.
    pub fn saved_sticker_dir(&self) -> PathBuf {
        self.state.join("stickers")
    }

    /// Cached profile-picture path. `full` selects the info-dialog size.
    pub fn avatar_file(&self, id: &str, full: bool) -> PathBuf {
        let stem: String = id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        self.avatar_cache_dir()
            .join(format!("{stem}{}.jpg", if full { "-full" } else { "" }))
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        for dir in [&self.config, &self.state, &self.cache] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "evchat-paths-{label}-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
        ));
        std::fs::create_dir_all(&root).expect("scratch root");
        root
    }

    /// The whole point of the migration: after a rename the device keys and
    /// the message archive are still there, so the app does not look like a
    /// fresh install asking to link the phone again.
    #[test]
    fn adopting_an_earlier_name_carries_the_data_over() {
        let root = scratch("adopt");
        let old = AppDirs::under(&root.join("previous"));
        old.ensure().expect("old dirs");
        std::fs::write(old.session_db(), b"keys").expect("session");
        std::fs::write(old.settings_file(), b"{}").expect("settings");

        let new = AppDirs::under(&root.join("current"));
        new.adopt(&old);

        assert_eq!(std::fs::read(new.session_db()).expect("moved keys"), b"keys");
        assert!(new.settings_file().is_file());
        assert!(!old.state.exists(), "the old state directory is consumed");
    }

    /// A second run must not clobber the data the first one moved, and a
    /// half-finished move must not overwrite anything newer.
    #[test]
    fn adopting_never_overwrites_existing_data() {
        let root = scratch("keep");
        let old = AppDirs::under(&root.join("previous"));
        old.ensure().expect("old dirs");
        std::fs::write(old.session_db(), b"stale").expect("old session");

        let new = AppDirs::under(&root.join("current"));
        new.ensure().expect("new dirs");
        std::fs::write(new.session_db(), b"current").expect("new session");

        new.adopt(&old);

        assert_eq!(
            std::fs::read(new.session_db()).expect("kept"),
            b"current",
            "existing data wins over an earlier name"
        );
    }

    /// Adopting from itself would move a directory onto its own path.
    #[test]
    fn adopting_from_the_same_directory_is_a_no_op() {
        let root = scratch("same");
        let dirs = AppDirs::under(&root);
        dirs.ensure().expect("dirs");
        std::fs::write(dirs.session_db(), b"keys").expect("session");

        dirs.adopt(&dirs.clone());

        assert_eq!(std::fs::read(dirs.session_db()).expect("intact"), b"keys");
    }

    /// The chain has to stay ordered newest-first, or a user who skipped a
    /// release would have older data win over newer. The current identity
    /// must not appear in it, or the app would try to adopt from itself.
    #[test]
    fn the_rename_chain_is_ordered_newest_first() {
        assert_eq!(
            AppDirs::PREVIOUS_IDENTITIES,
            &[("me", "paolino", "evchat")]
        );
        assert!(!AppDirs::PREVIOUS_IDENTITIES.contains(&AppDirs::IDENTITY));
    }

    /// `adopt` moves directories instead of copying them, so an identity
    /// belonging to another application must never appear in the chain:
    /// installing evChat would take a co-installed FastsApp's session keys
    /// and unlink its phone. Only names evChat itself has shipped under
    /// belong here.
    #[test]
    fn the_chain_never_claims_another_application() {
        for (_, _, application) in AppDirs::PREVIOUS_IDENTITIES {
            assert_eq!(
                *application, "evchat",
                "{application} is another application's directory, not an earlier evChat one"
            );
        }
    }
}
