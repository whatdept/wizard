use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct SteamLibrary {
    pub games: Vec<steampunk::InstalledGame>,
}

pub fn scan_steam_library(mut library: ResMut<SteamLibrary>) {
    let games = steampunk::installed_games();
    let count = games.len();
    library.games = games;
    info!("Steam: {} installed games", count);
}
