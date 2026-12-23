use std::sync::Mutex;
use game::{Game, GameSnapshot, Direction};

mod game;

#[tauri::command]
fn get_game(state: tauri::State<'_, Mutex<Game>>) ->GameSnapshot {
    let game = state.lock().unwrap();

    game.snapshot()
}

#[tauri::command]
fn reset_game(state: tauri::State<'_, Mutex<Game>>) {
    state.lock().unwrap().reset();
}

#[tauri::command]
fn tick_game(state: tauri::State<'_, Mutex<Game>>) {
    state.lock().unwrap().tick();
}

#[tauri::command]
fn change_direction(
    state: tauri::State<'_, Mutex<Game>>,
    direction: Direction,
) {
    state.lock().unwrap().change_direction(direction);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(Game::new()))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_game, reset_game, tick_game, change_direction])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
