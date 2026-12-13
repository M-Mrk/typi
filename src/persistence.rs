//! responisble for saving all the user setting to disk

use anyhow::{Context, Ok, Result};
use std::{fs, path::PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct PersistanceStateData {
    pub selected_theme: usize,

    pub selected_text: usize,
    pub words_per_row: usize,
    pub words_in_window: usize,

    pub animations: bool,
}

pub struct PersistanceManager {
    local: bool,
}

impl PersistanceManager {
    pub fn new(local: bool) -> Self {
        Self { local }
    }

    fn get_path(&self) -> Result<PathBuf> {
        let path = if self.local {
            std::env::current_exe()
                .context("failed to determine exe path")?
                .parent()
                .context("executable path has no parent")?
                .join("typi.toml")
        } else {
            ProjectDirs::from("com", "M-Mrk", "typi")
                .context("failed to get project dirs")?
                .config_dir()
                .join("settings.toml")
        };

        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).context("failed to create missing directories")?;
        }

        Ok(path)
    }

    pub fn save(&self, data: impl Into<PersistanceStateData>) -> Result<()> {
        let pers_data = data.into();
        let pers_toml =
            toml::to_string_pretty(&pers_data).context("failed to serialize data to toml")?;

        let path = self.get_path()?;
        fs::write(path, pers_toml).context("failed to write toml to disk")?;
        Ok(())
    }

    pub fn load(&self) -> Result<Option<PersistanceStateData>> {
        let path = self.get_path()?;

        if !path.exists() {
            return Ok(None);
        }

        let raw_data = fs::read_to_string(path).context("failed to read saved data")?;
        let data: PersistanceStateData =
            toml::from_str(&raw_data).context("failed to parse saved toml to object")?;
        Ok(Some(data))
    }
}
