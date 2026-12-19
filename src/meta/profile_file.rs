use std::path::{Path, PathBuf};

use bevy::prelude::*;

use crate::meta::profile::{Profile, parse, serialize};

const APP_DIR: &str = "juego";
const FILE_NAME: &str = "perfil.txt";

pub struct ProfileFilePlugin;

impl Plugin for ProfileFilePlugin {
    fn build(&self, app: &mut App) {
        if capturing_screenshot() {
            return;
        }
        let path = resolve_profile_path();
        app.insert_resource(load_profile(&path))
            .insert_resource(ProfileFile(path))
            .add_systems(
                Last,
                save_profile
                    .run_if(resource_changed::<Profile>)
                    .run_if(not(resource_added::<Profile>)),
            );
    }
}

#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct ProfileFile(pub PathBuf);

pub fn profile_path(explicit: Option<PathBuf>, data_dir: Option<PathBuf>) -> PathBuf {
    explicit
        .or_else(|| data_dir.map(|dir| dir.join(APP_DIR).join(FILE_NAME)))
        .unwrap_or_else(|| PathBuf::from(FILE_NAME))
}

fn capturing_screenshot() -> bool {
    std::env::var_os("JUEGO_SCREENSHOT").is_some()
}

fn resolve_profile_path() -> PathBuf {
    let explicit = std::env::var_os("JUEGO_PROFILE").map(PathBuf::from);
    let data_dir =
        system_data_dir().filter(|dir| std::fs::create_dir_all(dir.join(APP_DIR)).is_ok());
    profile_path(explicit, data_dir)
}

fn system_data_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if cfg!(target_os = "macos") {
        home.map(|home| home.join("Library").join("Application Support"))
    } else if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home.map(|home| home.join(".local").join("share")))
    }
}

fn load_profile(path: &Path) -> Profile {
    std::fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

fn save_profile(profile: Res<Profile>, file: Res<ProfileFile>) {
    if let Err(error) = write_profile(&file.0, &profile) {
        warn!("não foi possível gravar o Perfil em {:?}: {error}", file.0);
    }
}

fn write_profile(path: &Path, profile: &Profile) -> std::io::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    let staging = path.with_extension("tmp");
    std::fs::write(&staging, serialize(profile))?;
    std::fs::rename(&staging, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_path_wins_over_the_data_dir() {
        let path = profile_path(
            Some(PathBuf::from("/tmp/teste.txt")),
            Some(PathBuf::from("/dados")),
        );
        assert_eq!(path, PathBuf::from("/tmp/teste.txt"));
    }

    #[test]
    fn data_dir_holds_the_profile_inside_the_game_folder() {
        let path = profile_path(None, Some(PathBuf::from("/dados")));
        assert_eq!(path, PathBuf::from("/dados/juego/perfil.txt"));
    }

    #[test]
    fn without_data_dir_the_profile_stays_in_the_current_folder() {
        assert_eq!(profile_path(None, None), PathBuf::from("perfil.txt"));
    }

    #[test]
    fn written_profile_loads_back_and_missing_file_is_the_default() {
        let dir = std::env::temp_dir().join(format!("juego_perfil_{}", std::process::id()));
        let path = dir.join(FILE_NAME);
        let profile = Profile {
            runs_played: 5,
            victories: 1,
            best_round: 15,
            ..Profile::default()
        };
        write_profile(&path, &profile).unwrap();
        assert_eq!(load_profile(&path), profile);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(load_profile(&path), Profile::default());
    }
}
