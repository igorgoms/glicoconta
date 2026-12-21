#[path = "../../src/api.rs"]
mod api;
#[path = "../../src/calc.rs"]
mod calc;
#[path = "../../src/foods.rs"]
mod foods;
#[path = "../../src/json.rs"]
mod json;
#[path = "../../src/models.rs"]
mod models;
#[path = "../../src/store.rs"]
mod store;

use std::sync::Mutex;
use store::{AppData, Store};
use tauri::{Manager, State};

struct AppState(Mutex<(Store, AppData)>);

#[tauri::command]
fn api_request(
    method: String,
    path: String,
    query: String,
    body: String,
    state: State<'_, AppState>,
) -> String {
    let mut guard = state.0.lock().unwrap();
    let (store, data) = &mut *guard;
    match api::handle_api(&method, &path, &query, &body, store, data) {
        Some(r) => r.body,
        None => r#"{"error":"Rota nao encontrada"}"#.to_string(),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            let data_path = dir.join("glicoconta.json");
            let store = Store::new(data_path);
            let data = store.load();
            app.manage(AppState(Mutex::new((store, data))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![api_request])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar GlicoConta");
}
