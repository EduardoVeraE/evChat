//! No in-app distribution until evChat has an owned feed and signing policy.
//! Preserve the interface types, but never construct the upstream updater.

pub use fastframe_update::{
    DownloadState, Installation, Kind, Prepared, Release, Source, Unsupported, Updater,
};

pub const UNAVAILABLE: &str = concat!(
    "In-app updates are unavailable. Update manually using a trusted ",
    env!("EVCHAT_NAME"),
    " build."
);

/// All worker update commands fail before any client or helper is created.
pub fn updater() -> anyhow::Result<Updater> {
    anyhow::bail!(UNAVAILABLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_no_update_transport_or_installer() {
        assert!(matches!(updater(), Err(error) if error.to_string() == UNAVAILABLE));
    }
}
