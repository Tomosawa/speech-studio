use std::path::{Path, PathBuf};

pub(super) fn register_local_install(repo_root: &Path) {
    studio_hub_client::neighbors::register("speech", super::service::app_version(), repo_root);
}

pub(super) fn neighbors(repo_root: &Path) -> Vec<(String, PathBuf)> {
    studio_hub_client::neighbors::others(repo_root)
        .into_iter()
        .map(|n| (n.app, n.data_dir))
        .collect()
}
