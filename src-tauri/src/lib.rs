use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::Manager;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Anime {
    id: usize,
    title: String,
    tag: String,
    category: String,
    address: String,
    episode_count: usize,
    has_special: bool,
    #[serde(default)]
    covers: Vec<String>,
}

// 把 "1-夯" 这种名字的前缀去掉
fn strip_number_prefix(name: &str) -> &str {
    name.split_once('-').map_or(name, |(_, rest)| rest)
}

fn parse_tag(name: &str) -> Option<&str> {
    let tag = strip_number_prefix(name);
    match tag {
        "夯" | "顶级" | "NPC" | "拉" => Some(tag),
        _ => None,
    }
}

// 读取某目录下的所有一级子文件夹，并排序保证每次结果顺序一致
fn child_dirs(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("读取目录失败 {}: {e}", dir.display()))?;

    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("读取目录项失败 {}: {e}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            dirs.push(path);
        }
    }

    dirs.sort();
    Ok(dirs)
}

// 递归统计 .mp4：普通视频算一集，文件名以“特典”结尾的只标记 has_special
fn count_episodes(dir: &Path) -> Result<(usize, bool), String> {
    let mut episode_count = 0usize;
    let mut has_special = false;

    let entries = fs::read_dir(dir).map_err(|e| format!("读取目录失败 {}: {e}", dir.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("读取目录项失败 {}: {e}", dir.display()))?;
        let path = entry.path();

        if path.is_dir() {
            let (count, special) = count_episodes(&path)?;
            episode_count += count;
            has_special |= special;
            continue;
        }

        if !path.is_file() {
            continue;
        }

        let ext = path.extension().unwrap_or_default().to_string_lossy();
        if !ext.eq_ignore_ascii_case("mp4") {
            continue;
        }

        let stem = path.file_stem().unwrap_or_default().to_string_lossy();

        if stem.ends_with("特典") {
            has_special = true;
        } else {
            episode_count += 1;
        }
    }

    Ok((episode_count, has_special))
}

// 递归收集所有 .mp4 文件
fn collect_mp4_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("读取目录失败 {}: {e}", dir.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("读取目录项失败 {}: {e}", dir.display()))?;
        let path = entry.path();

        if path.is_dir() {
            collect_mp4_files(&path, files)?;
            continue;
        }

        if !path.is_file() {
            continue;
        }

        let ext = path.extension().unwrap_or_default().to_string_lossy();
        if ext.eq_ignore_ascii_case("mp4") {
            files.push(path);
        }
    }

    Ok(())
}

// 递归收集所有 cover_*.jpg，保存绝对路径
fn collect_covers(dir: &Path, covers: &mut Vec<String>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("读取目录失败 {}: {e}", dir.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("读取目录项失败 {}: {e}", dir.display()))?;
        let path = entry.path();

        if path.is_dir() {
            collect_covers(&path, covers)?;
            continue;
        }

        if !path.is_file() {
            continue;
        }

        let ext = path.extension().unwrap_or_default().to_string_lossy();
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();

        if ext.eq_ignore_ascii_case("jpg") && stem.starts_with("cover_") {
            covers.push(path.to_string_lossy().into_owned());
        }
    }

    Ok(())
}

// 找 PotPlayer 的安装位置
fn find_potplayer() -> Option<PathBuf> {
    [
        r"D:\PotPlayer\PotPlayerMini64.exe",
        r"C:\Program Files\DAUM\PotPlayer\PotPlayerMini64.exe",
        r"C:\Program Files\DAUM\PotPlayer\PotPlayerMini.exe",
        r"C:\Program Files (x86)\DAUM\PotPlayer\PotPlayerMini.exe",
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|path| path.is_file())
}

// 把一个标签目录下的直接子文件夹收集为番剧
fn collect_from_tag(
    tag_dir: &Path,
    category: &str,
    tag: &str,
    list: &mut Vec<Anime>,
) -> Result<(), String> {
    for item_dir in child_dirs(tag_dir)? {
        let title = item_dir
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        if title == "Buffer" {
            continue;
        }

        let (episode_count, has_special) = count_episodes(&item_dir)?;

        let mut covers = Vec::new();
        collect_covers(&item_dir, &mut covers)?;
        covers.sort();

        list.push(Anime {
            id: list.len() + 1,
            title,
            tag: tag.to_string(),
            category: category.to_string(),
            address: item_dir.to_string_lossy().into_owned(),
            episode_count,
            has_special,
            covers,
        });
    }

    Ok(())
}

#[tauri::command]
fn scan_anime(root: String) -> Result<usize, String> {
    let root_path = Path::new(&root);

    if !root_path.is_dir() {
        return Err(format!("不是有效的文件夹：{root}"));
    }

    let mut list: Vec<Anime> = Vec::new();

    // 1-主社/<社团>/<标签>/<番剧>
    let main_group = root_path.join("1-主社");
    if main_group.is_dir() {
        for studio_dir in child_dirs(&main_group)? {
            let studio_name = studio_dir
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();

            if studio_name == "Buffer" {
                continue;
            }

            let category = strip_number_prefix(&studio_name).trim().to_string();

            for tag_dir in child_dirs(&studio_dir)? {
                let tag_name = tag_dir
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();

                let Some(tag) = parse_tag(&tag_name) else {
                    continue;
                };

                collect_from_tag(&tag_dir, &category, tag, &mut list)?;
            }
        }
    }

    // 2-小社/<标签>/<番剧> 和 3-泡面番/<标签>/<番剧>
    for group_name in ["2-小社", "3-泡面番"] {
        let group_dir = root_path.join(group_name);
        if !group_dir.is_dir() {
            continue;
        }

        let category = strip_number_prefix(group_name).to_string();

        for tag_dir in child_dirs(&group_dir)? {
            let tag_name = tag_dir
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();

            let Some(tag) = parse_tag(&tag_name) else {
                continue;
            };

            collect_from_tag(&tag_dir, &category, tag, &mut list)?;
        }
    }

    // 写到所选根目录下的 anime.json
    let output_path = root_path.join("anime.json");
    let json = serde_json::to_string_pretty(&list).map_err(|e| format!("生成 JSON 失败：{e}"))?;

    fs::write(&output_path, json)
        .map_err(|e| format!("写入 {} 失败：{e}", output_path.display()))?;

    Ok(list.len())
}

#[tauri::command]
fn load_anime_list(app: tauri::AppHandle, root: String) -> Result<Vec<Anime>, String> {
    let root_path = Path::new(&root);

    app.asset_protocol_scope()
        .allow_directory(root_path, true)
        .map_err(|e| format!("授权图片目录失败：{e}"))?;

    let path = root_path.join("anime.json");

    let text =
        fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败：{e}", path.display()))?;

    serde_json::from_str::<Vec<Anime>>(&text)
        .map_err(|e| format!("解析 {} 失败：{e}", path.display()))
}

#[tauri::command]
fn open_episode(address: String, episode: usize) -> Result<(), String> {
    let anime_dir = Path::new(&address);

    if !anime_dir.is_dir() {
        return Err(format!("番剧文件夹不存在：{address}"));
    }

    let mut files = Vec::new();
    collect_mp4_files(anime_dir, &mut files)?;

    let mut episodes: Vec<PathBuf> = Vec::new();
    let mut specials: Vec<PathBuf> = Vec::new();

    for file in files {
        let is_special = file
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .ends_with("特典");

        if is_special {
            specials.push(file);
        } else {
            episodes.push(file);
        }
    }

    episodes.sort();
    specials.sort();

    // episode == 0 表示特典，其他从 1 开始
    let target = if episode == 0 {
        specials
            .first()
            .ok_or_else(|| "这部番剧没有特典".to_string())?
    } else {
        episodes
            .get(episode - 1)
            .ok_or_else(|| "没有找到这一话".to_string())?
    };

    let player =
        find_potplayer().ok_or_else(|| "没有找到 PotPlayer，请检查安装路径".to_string())?;

    Command::new(player)
        .arg(target)
        .spawn()
        .map_err(|e| format!("启动 PotPlayer 失败：{e}"))?;

    Ok(())
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            scan_anime,
            load_anime_list,
            open_episode
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
