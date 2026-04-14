#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use lopdf::Document;
use serde::Serialize;
use std::path::PathBuf;
use std::fs;
use tauri::Emitter;

#[derive(Clone, Serialize)]
struct FileInfo {
    path: String,
    name: String,
    size: String,
    page_count: Option<u32>,
}

#[derive(Clone, Serialize)]
struct ProgressPayload {
    current: usize,
    total: usize,
    filename: String,
}

#[derive(Clone, Serialize)]
struct ResultPayload {
    success: bool,
    input_path: String,
    output_path: String,
    error: Option<String>,
}

#[tauri::command]
fn unlock_pdf(
    file_path: String,
    password: Option<String>,
    output_folder: Option<String>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let path = PathBuf::from(&file_path);
    
    if !path.exists() {
        return Err("File does not exist".to_string());
    }

    let mut doc = Document::load(&path).map_err(|e| format!("Cannot load PDF: {}", e))?;

    if doc.is_encrypted() {
        let pwd = password.unwrap_or_else(|| "".to_string());
        if let Err(e) = doc.decrypt(&pwd) {
            eprintln!("Decrypt warning: {}", e);
        }
    }

    if doc.trailer.get(b"Encrypt").is_ok() {
        let _ = doc.trailer.remove(b"Encrypt");
    }

    if doc.trailer.get(b"Perms").is_ok() {
        let _ = doc.trailer.remove(b"Perms");
    }

    let stem = path.file_stem().unwrap().to_string_lossy();
    let ext = path.extension().unwrap().to_string_lossy();
    
    let output_dir = if let Some(folder) = output_folder {
        PathBuf::from(folder)
    } else {
        path.parent().unwrap().to_path_buf()
    };
    
    let output_path = output_dir.join(format!("{}_unlocked.{}", stem, ext));
    let output_str = output_path.to_string_lossy().to_string();
    
    doc.save(&output_path).map_err(|e| format!("Save failed: {}", e))?;

    let _ = app.emit("unlock-complete", ResultPayload {
        success: true,
        input_path: file_path,
        output_path: output_str.clone(),
        error: None,
    });

    Ok(output_str)
}

#[tauri::command]
fn process_files(
    files: Vec<String>,
    password: Option<String>,
    output_folder: Option<String>,
    app: tauri::AppHandle,
) -> Vec<ResultPayload> {
    let total = files.len();
    let mut results = Vec::new();

    for (i, file_path) in files.iter().enumerate() {
        let filename = PathBuf::from(&file_path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();

        let _ = app.emit("process-progress", ProgressPayload {
            current: i + 1,
            total,
            filename: filename.clone(),
        });

        match unlock_pdf(file_path.clone(), password.clone(), output_folder.clone(), app.clone()) {
            Ok(output_path) => {
                results.push(ResultPayload {
                    success: true,
                    input_path: file_path.clone(),
                    output_path,
                    error: None,
                });
            }
            Err(e) => {
                results.push(ResultPayload {
                    success: false,
                    input_path: file_path.clone(),
                    output_path: String::new(),
                    error: Some(e),
                });
            }
        }
    }

    results
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn format_size(bytes: u64) -> String {
    let kb: f64 = 1024.0;
    let mb: f64 = 1024.0 * 1024.0;
    let gb: f64 = 1024.0 * 1024.0 * 1024.0;
    
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < (1024 * 1024) as u64 {
        format!("{:.1} KB", bytes as f64 / kb)
    } else if bytes < (1024 * 1024 * 1024) as u64 {
        format!("{:.1} MB", bytes as f64 / mb)
    } else {
        format!("{:.1} GB", bytes as f64 / gb)
    }
}

#[tauri::command]
fn get_file_info(file_path: String) -> Result<FileInfo, String> {
    let path = PathBuf::from(&file_path);
    
    if !path.exists() {
        return Err("File does not exist".to_string());
    }
    
    let name = path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    
    let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;
    let size = format_size(metadata.len());
    
    let page_count = if file_path.to_lowercase().ends_with(".pdf") {
        match Document::load(&path) {
            Ok(doc) => {
                let pages = doc.get_pages();
                if pages.is_empty() {
                    None
                } else {
                    Some(pages.len() as u32)
                }
            }
            Err(_) => None,
        }
    } else {
        None
    };
    
    Ok(FileInfo {
        path: file_path,
        name,
        size,
        page_count,
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            unlock_pdf,
            process_files,
            open_folder,
            get_file_info
        ])
        .run(tauri::generate_context!())
        .expect("启动失败");
}
