#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{fs, path::{Path, PathBuf}, process::Command};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct FileResult { path: String, content: String }
#[derive(Serialize, Deserialize, Default)]
struct Settings { commun: Option<String>, perso: Option<String> }
fn settings_path() -> Result<PathBuf, String> {
    let dir = dirs::config_dir().ok_or("Dossier de configuration introuvable")?.join("ShortHub");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("paths.json"))
}
fn settings() -> Settings {
    settings_path().ok().and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
fn remember(kind: &str, path: &str) -> Result<(), String> {
    let mut s = settings();
    match kind { "commun" => s.commun = Some(path.to_owned()), "perso" => s.perso = Some(path.to_owned()), _ => return Err("Type inconnu".into()) }
    fs::write(settings_path()?, serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}
fn resolved(kind: &str, path: Option<String>) -> Result<String, String> {
    path.or_else(|| { let s = settings(); match kind { "commun" => s.commun, "perso" => s.perso, _ => None } })
        .ok_or("Aucun fichier mémorisé".into())
}
#[tauri::command]
fn pick_json(save: bool, suggested: String) -> Option<String> {
    let dialog = rfd::FileDialog::new().add_filter("JSON", &["json"]);
    let dialog = if suggested.is_empty() { dialog } else { dialog.set_file_name(&suggested) };
    let selected = if save { dialog.save_file() } else { dialog.pick_file() };
    selected.map(|p| p.to_string_lossy().to_string())
}
#[tauri::command]
fn read_json(kind: String, path: Option<String>) -> Result<FileResult, String> {
    let path = resolved(&kind, path)?;
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let data: serde_json::Value = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    if !data.get("categories").is_some_and(|v| v.is_array()) { return Err("JSON sans tableau categories".into()); }
    remember(&kind, &path)?;
    Ok(FileResult { path, content })
}
#[tauri::command]
fn write_json(kind: String, path: String, content: String) -> Result<(), String> {
    let data: serde_json::Value = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    if !data.get("categories").is_some_and(|v| v.is_array()) { return Err("JSON invalide".into()); }
    if !Path::new(&path).extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) { return Err("Extension JSON requise".into()); }
    fs::write(&path, content).map_err(|e| e.to_string())?;
    remember(&kind, &path)
}
#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    if !p.is_dir() { return Err("Dossier introuvable ou inaccessible".into()); }
    Command::new("explorer.exe").arg(p).spawn().map_err(|e| e.to_string())?;
    Ok(())
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![pick_json, read_json, write_json, open_folder])
        .run(tauri::generate_context!())
        .expect("Erreur au démarrage de ShortHub");
}
