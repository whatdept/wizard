use bevy::prelude::*;

pub fn report_connections() {
    let epic_manifests = epicurus::installed_manifests();

    info!(
        "Epic Games Store: {} installed items",
        epic_manifests.len()
    );

    match goggins::database_path() {
        Some(database) => info!("GOG Galaxy: library database at {}", database.display()),
        None => info!("GOG Galaxy: not detected"),
    }

    match steampunk::installation_dir() {
        Some(dir) => info!("Steam: installed at {}", dir.display()),
        None => info!("Steam: not detected"),
    }
}
