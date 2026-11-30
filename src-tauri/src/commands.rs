use std::collections::HashMap;
use std::path::Path;
use tauri::State;

use crate::ai_copilot;
use crate::cleaner;
use crate::clients;
use crate::db::{self, Database};
use crate::devops;
use crate::disk_analyzer;
use crate::git_providers;
use crate::knowledge;
use crate::opener;
use crate::processes;
use crate::settings_policy;
use crate::social_bridge;
use crate::studio;
use crate::telemetry;
use crate::uptime;
use crate::workspace;

pub type WorkspaceRecord = db::Workspace;

pub struct AppState {
    pub db: Database,
    pub secrets: Box<dyn crate::secrets::SecretStore>,
}

#[tauri::command]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub async fn get_system_metrics() -> Result<telemetry::SystemMetrics, String> {
    tokio::task::spawn_blocking(telemetry::collect_system_metrics)
        .await
        .map_err(|err| format!("telemetry task failed: {err}"))
}

#[tauri::command]
pub async fn scan_dev_processes() -> Result<processes::DevProcessReport, String> {
    tokio::task::spawn_blocking(processes::scan_dev_processes)
        .await
        .map_err(|err| format!("process scan task failed: {err}"))
}

#[tauri::command]
pub fn kill_dev_process(
    pid: u32,
    force: Option<bool>,
    started_at: Option<u64>,
) -> Result<processes::KillOutcome, String> {
    processes::kill_dev_process_checked(pid, force.unwrap_or(false), started_at)
}

#[tauri::command]
pub fn list_workspaces(state: State<'_, AppState>) -> Result<Vec<WorkspaceRecord>, String> {
    state
        .db
        .list_workspaces()
        .map_err(|err| format!("failed to list workspaces: {err}"))
}

#[tauri::command]
pub fn add_workspace(
    path: String,
    label: Option<String>,
    state: State<'_, AppState>,
) -> Result<WorkspaceRecord, String> {
    let trimmed_path = path.trim();
    if trimmed_path.is_empty() {
        return Err("workspace path cannot be empty".to_string());
    }

    let resolved_label = label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            Path::new(trimmed_path)
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(trimmed_path)
                .to_string()
        });

    state
        .db
        .add_workspace(trimmed_path, &resolved_label)
        .map_err(|err| format!("failed to add workspace: {err}"))
}

#[tauri::command]
pub fn remove_workspace(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    state
        .db
        .remove_workspace(id)
        .map(|_| ())
        .map_err(|err| format!("failed to remove workspace: {err}"))
}

#[tauri::command]
pub async fn pick_workspace_dir() -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(opener::pick_directory)
        .await
        .map_err(|err| format!("folder picker task failed: {err}"))?
}

#[tauri::command]
pub async fn scan_workspaces(
    state: State<'_, AppState>,
) -> Result<workspace::WorkspaceScanReport, String> {
    let roots: Vec<(String, String)> = state
        .db
        .list_workspaces()
        .map_err(|err| format!("failed to load workspaces: {err}"))?
        .into_iter()
        .map(|ws| (ws.path, ws.label))
        .collect();

    let custom_urls: HashMap<String, String> = state
        .db
        .list_project_urls()
        .map_err(|err| format!("failed to load project urls: {err}"))?
        .into_iter()
        .map(|rec| (rec.project_path, rec.url))
        .collect();

    tokio::task::spawn_blocking(move || workspace::scan_workspaces(&roots, &custom_urls))
        .await
        .map_err(|err| format!("workspace scan task failed: {err}"))
}

#[tauri::command]
pub async fn clean_project_caches(
    paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<workspace::CleanResult, String> {
    let roots: Vec<std::path::PathBuf> = state
        .db
        .list_workspaces()
        .map_err(|err| format!("failed to load workspaces: {err}"))?
        .into_iter()
        .map(|ws| std::path::PathBuf::from(ws.path))
        .collect();
    tokio::task::spawn_blocking(move || {
        let result = workspace::clean_reclaimable_paths_within(&paths, &roots)?;
        disk_analyzer::invalidate_all_disk_caches();
        cleaner::invalidate_cleaner_cache();
        Ok(result)
    })
    .await
    .map_err(|err| format!("cache cleanup task failed: {err}"))?
}

#[tauri::command]
pub fn save_project_url(
    project_path: String,
    url: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let trimmed_path = project_path.trim();
    if trimmed_path.is_empty() {
        return Err("project_path cannot be empty".to_string());
    }

    let trimmed_url = url.trim();
    if trimmed_url.is_empty() {
        state
            .db
            .delete_project_url(trimmed_path)
            .map(|_| ())
            .map_err(|err| format!("failed to delete project url: {err}"))
    } else {
        state
            .db
            .set_project_url(trimmed_path, trimmed_url)
            .map(|_| ())
            .map_err(|err| format!("failed to save project url: {err}"))
    }
}

#[tauri::command]
pub async fn check_uptime(
    targets: Vec<(String, String)>,
) -> Result<Vec<uptime::UptimeResult>, String> {
    Ok(uptime::check_urls(targets).await)
}

#[tauri::command]
pub fn open_in_file_manager(path: String) -> Result<(), String> {
    opener::open_in_file_manager(&path)
}

#[tauri::command]
pub fn open_in_ide(
    path: String,
    ide: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let explicit = ide
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let resolved_ide = match explicit {
        Some(v) => Some(v),
        None => state
            .db
            .get_setting("preferred_ide")
            .map_err(|err| format!("failed to read preferred_ide setting: {err}"))?
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
    };

    opener::open_in_ide(&path, resolved_ide.as_deref())
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    opener::open_url(&url)
}

const SECRET_SETTING_KEYS: [&str; 2] = ["github_token", "gitlab_token"];
const SECRET_MASK_SENTINEL: &str = "__CONFIGURED__";

/// Settings as the webview may see them: token values are replaced by a mask sentinel.
fn settings_view(
    db: &Database,
    secrets: &dyn crate::secrets::SecretStore,
) -> Result<HashMap<String, String>, String> {
    let pairs = db
        .list_settings()
        .map_err(|err| format!("failed to list settings: {err}"))?;
    let mut masked: HashMap<String, String> = pairs
        .into_iter()
        .filter(|(k, _)| !SECRET_SETTING_KEYS.contains(&k.as_str()))
        .collect();
    for key in crate::secrets::configured_tokens(secrets) {
        masked.insert(key.to_string(), SECRET_MASK_SENTINEL.to_string());
    }
    Ok(masked)
}

/// Validates every value first, then writes: tokens to the keychain, the rest to SQLite.
fn store_settings(
    db: &Database,
    secrets: &dyn crate::secrets::SecretStore,
    settings: HashMap<String, String>,
) -> Result<(), String> {
    // A masked sentinel sent back means "unchanged": keep the stored token.
    let incoming: HashMap<String, String> = settings
        .into_iter()
        .filter(|(key, value)| {
            !(SECRET_SETTING_KEYS.contains(&key.trim()) && value == SECRET_MASK_SENTINEL)
        })
        .map(|(key, value)| (key.trim().to_string(), value))
        .collect();
    let validated = settings_policy::sanitize_settings(&incoming)?;
    for (key, value) in validated {
        if SECRET_SETTING_KEYS.contains(&key.as_str()) {
            crate::secrets::save_token(secrets, &key, &value)?;
            continue;
        }
        db.set_setting(&key, &value)
            .map_err(|err| format!("failed to save setting '{key}': {err}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<HashMap<String, String>, String> {
    settings_view(&state.db, state.secrets.as_ref())
}

#[tauri::command]
pub fn save_settings(
    settings: HashMap<String, String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    store_settings(&state.db, state.secrets.as_ref(), settings)
}

fn load_settings_map(state: &State<'_, AppState>) -> Result<HashMap<String, String>, String> {
    let pairs = state
        .db
        .list_settings()
        .map_err(|err| format!("failed to load settings: {err}"))?;
    let mut map: HashMap<String, String> = pairs.into_iter().collect();
    crate::secrets::overlay_tokens(&mut map, state.secrets.as_ref())?;
    Ok(map)
}

#[tauri::command]
pub async fn check_git_providers(
    state: State<'_, AppState>,
) -> Result<git_providers::GitProviderStatus, String> {
    let settings = load_settings_map(&state)?;
    tokio::task::spawn_blocking(move || git_providers::check_git_providers(&settings))
        .await
        .map_err(|err| format!("git provider check task failed: {err}"))
}

#[tauri::command]
pub async fn list_remote_repos(
    provider: String,
    state: State<'_, AppState>,
) -> Result<Vec<git_providers::RemoteRepo>, String> {
    let settings = load_settings_map(&state)?;
    git_providers::list_remote_repos(&provider, &settings).await
}

#[tauri::command]
pub async fn clone_repo(
    clone_url: String,
    target_workspace_dir: String,
    folder_name: Option<String>,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        git_providers::clone_repo(&clone_url, &target_workspace_dir, folder_name.as_deref())
    })
    .await
    .map_err(|err| format!("clone repo task failed: {err}"))?
}

#[tauri::command]
pub async fn create_local_project(
    workspace_dir: String,
    name: String,
    template: String,
    create_github_remote: bool,
    private: bool,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        git_providers::create_local_project(
            &workspace_dir,
            &name,
            &template,
            create_github_remote,
            private,
        )
    })
    .await
    .map_err(|err| format!("create local project task failed: {err}"))?
}

#[tauri::command]
pub async fn fetch_social_snapshot(
    trial_settings: Option<HashMap<String, String>>,
    state: State<'_, AppState>,
) -> Result<social_bridge::SocialBridgeSnapshot, String> {
    let mut settings = load_settings_map(&state)?;
    if let Some(trial) = trial_settings {
        settings = settings_policy::with_trial_values(&settings, &trial)?;
    }
    Ok(social_bridge::fetch_social_snapshot(&settings).await)
}

#[tauri::command]
pub async fn inspect_knowledge_hub(
    state: State<'_, AppState>,
) -> Result<knowledge::KnowledgeOverview, String> {
    let scrapling_dir = state
        .db
        .get_setting("scrapling_dir")
        .map_err(|err| format!("failed to read scrapling_dir setting: {err}"))?;

    tokio::task::spawn_blocking(move || knowledge::inspect_knowledge_hub(scrapling_dir.as_deref()))
        .await
        .map_err(|err| format!("knowledge hub inspect task failed: {err}"))
}

#[tauri::command]
pub async fn search_knowledge_hub(
    query: String,
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Vec<knowledge::KnowledgeSearchHit>, String> {
    let scrapling_dir = state
        .db
        .get_setting("scrapling_dir")
        .map_err(|err| format!("failed to read scrapling_dir setting: {err}"))?
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Bilgi bankası dizini (scrapling_dir) yapılandırılmadı.".to_string())?;

    let effective_limit = limit.unwrap_or(20);
    tokio::task::spawn_blocking(move || {
        knowledge::search_knowledge_hub(&scrapling_dir, &query, effective_limit)
    })
    .await
    .map_err(|err| format!("knowledge hub search task failed: {err}"))?
}

#[tauri::command]
pub async fn check_ai_status(
    trial_settings: Option<HashMap<String, String>>,
    state: State<'_, AppState>,
) -> Result<ai_copilot::AiStatus, String> {
    let mut settings = load_settings_map(&state)?;
    if let Some(trial) = trial_settings {
        settings = settings_policy::with_trial_values(&settings, &trial)?;
    }
    Ok(ai_copilot::check_ai_status(&settings).await)
}

#[tauri::command]
pub async fn ai_chat(
    messages: Vec<ai_copilot::CopilotMessage>,
    state: State<'_, AppState>,
) -> Result<ai_copilot::CopilotReply, String> {
    let settings = load_settings_map(&state)?;
    let workspace_count = state.db.list_workspaces().map(|ws| ws.len()).unwrap_or(0);

    let live_summary = tokio::task::spawn_blocking(move || {
        let metrics = telemetry::collect_system_metrics();
        let proc_report = processes::scan_dev_processes();
        let mem_used_gb = metrics.mem_used_bytes as f64 / 1_073_741_824.0;
        let mem_total_gb = metrics.mem_total_bytes as f64 / 1_073_741_824.0;
        let disk_avail_gb = metrics.disk_available_bytes as f64 / 1_073_741_824.0;

        format!(
            "CPU: {:.1}% | RAM: {:.1}/{:.1} GB ({:.0}%, {}) | Disk Boş: {:.1} GB ({:.0}% dolu) | Geliştirici Süreci: {} (Zombi adayı: {}, Dinlenen port: {}) | Kayıtlı Çalışma Alanı: {}",
            metrics.cpu_usage_pct,
            mem_used_gb,
            mem_total_gb,
            metrics.mem_used_pct,
            metrics.mem_pressure,
            disk_avail_gb,
            metrics.disk_used_pct,
            proc_report.processes.len(),
            proc_report.zombie_count,
            proc_report.listening_ports_count,
            workspace_count,
        )
    })
    .await
    .map_err(|err| format!("live summary task failed: {err}"))?;

    Ok(ai_copilot::ai_chat(&messages, &live_summary, &settings).await)
}

#[tauri::command]
pub async fn scan_creative_caches() -> Result<Vec<studio::CreativeCacheItem>, String> {
    tokio::task::spawn_blocking(studio::scan_creative_caches)
        .await
        .map_err(|err| format!("creative cache scan task failed: {err}"))
}

#[tauri::command]
pub async fn inspect_media_file(path: String) -> Result<studio::MediaProbeResult, String> {
    tokio::task::spawn_blocking(move || studio::inspect_media_file(&path))
        .await
        .map_err(|err| format!("media probe task failed: {err}"))?
}

#[tauri::command]
pub async fn pick_media_file() -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(studio::pick_media_file)
        .await
        .map_err(|err| format!("media picker task failed: {err}"))?
}

#[tauri::command]
pub async fn scan_local_ai_models(
    state: State<'_, AppState>,
) -> Result<Vec<studio::LocalAiModel>, String> {
    let settings = load_settings_map(&state)?;
    Ok(studio::scan_local_ai_models(&settings).await)
}

#[tauri::command]
pub async fn inspect_docker() -> Result<devops::DockerOverview, String> {
    tokio::task::spawn_blocking(devops::inspect_docker)
        .await
        .map_err(|err| format!("docker inspect task failed: {err}"))
}

#[tauri::command]
pub async fn docker_container_action(id: String, action: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || devops::docker_container_action(&id, &action))
        .await
        .map_err(|err| format!("docker action task failed: {err}"))?
}

#[tauri::command]
pub async fn scan_env_hygiene(
    state: State<'_, AppState>,
) -> Result<Vec<devops::EnvHygieneItem>, String> {
    let roots: Vec<(String, String)> = state
        .db
        .list_workspaces()
        .map_err(|err| format!("failed to load workspaces for env hygiene: {err}"))?
        .into_iter()
        .map(|ws| (ws.path, ws.label))
        .collect();

    tokio::task::spawn_blocking(move || {
        let scan = workspace::scan_workspaces(&roots, &HashMap::new());
        let projects: Vec<(String, String)> = scan
            .projects
            .into_iter()
            .map(|p| (p.name, p.path))
            .collect();
        devops::scan_env_hygiene(&projects)
    })
    .await
    .map_err(|err| format!("env hygiene scan task failed: {err}"))
}

#[tauri::command]
pub async fn preview_focus_mode_render() -> Result<Vec<devops::FocusKillCandidate>, String> {
    tokio::task::spawn_blocking(devops::preview_focus_mode_render)
        .await
        .map_err(|err| format!("focus preview task failed: {err}"))
}

#[tauri::command]
pub async fn activate_focus_mode(
    mode: String,
    confirmed_pids: Option<Vec<u32>>,
) -> Result<devops::FocusModeResult, String> {
    let confirmed = confirmed_pids.unwrap_or_default();
    tokio::task::spawn_blocking(move || devops::activate_focus_mode(&mode, &confirmed))
        .await
        .map_err(|err| format!("focus mode task failed: {err}"))?
}

#[tauri::command]
pub async fn check_full_disk_access() -> Result<bool, String> {
    tokio::task::spawn_blocking(disk_analyzer::check_full_disk_access)
        .await
        .map_err(|err| format!("full disk access check failed: {err}"))
}

#[tauri::command]
pub async fn open_full_disk_access_settings() -> Result<(), String> {
    tokio::task::spawn_blocking(disk_analyzer::open_full_disk_access_settings)
        .await
        .map_err(|err| format!("open full disk access settings failed: {err}"))?
}

#[tauri::command]
pub async fn get_cached_disk_breakdown(
) -> Result<Option<disk_analyzer::CachedDiskBreakdown>, String> {
    tokio::task::spawn_blocking(disk_analyzer::get_cached_disk_breakdown)
        .await
        .map_err(|err| format!("cached disk breakdown task failed: {err}"))
}

#[tauri::command]
pub async fn scan_disk_breakdown(
    target_dir: Option<String>,
    include_protected: Option<bool>,
) -> Result<disk_analyzer::DiskBreakdownReport, String> {
    let full = include_protected.unwrap_or(false);
    tokio::task::spawn_blocking(move || {
        disk_analyzer::scan_disk_breakdown(target_dir.as_deref(), full)
    })
    .await
    .map_err(|err| format!("disk breakdown scan task failed: {err}"))?
}

#[tauri::command]
pub async fn move_path_to_trash(path: String) -> Result<u64, String> {
    tokio::task::spawn_blocking(move || disk_analyzer::move_path_to_trash(&path))
        .await
        .map_err(|err| format!("move to trash task failed: {err}"))?
}

#[tauri::command]
pub async fn prepare_permanent_delete(
    path: String,
) -> Result<disk_analyzer::PermanentDeleteTicket, String> {
    tokio::task::spawn_blocking(move || disk_analyzer::prepare_permanent_delete(&path))
        .await
        .map_err(|err| format!("permanent delete preview task failed: {err}"))?
}

#[tauri::command]
pub async fn delete_path_permanently(path: String, token: String) -> Result<u64, String> {
    tokio::task::spawn_blocking(move || disk_analyzer::delete_path_permanently(&path, &token))
        .await
        .map_err(|err| format!("permanent delete task failed: {err}"))?
}

#[tauri::command]
pub async fn scan_disk_ai_models(
    state: State<'_, AppState>,
) -> Result<Vec<disk_analyzer::DiskAiModel>, String> {
    let settings = load_settings_map(&state)?;
    let live_models = studio::scan_local_ai_models(&settings).await;
    let active_ids: Vec<String> = live_models.into_iter().map(|m| m.id).collect();
    tokio::task::spawn_blocking(move || disk_analyzer::scan_disk_ai_models(&active_ids))
        .await
        .map_err(|err| format!("scan disk ai models task failed: {err}"))
}

#[tauri::command]
pub async fn get_cached_cleaner_scan() -> Result<Option<cleaner::CleanerScanReport>, String> {
    tokio::task::spawn_blocking(cleaner::get_cached_cleaner_scan)
        .await
        .map_err(|err| format!("cached cleaner scan failed: {err}"))
}

#[tauri::command]
pub async fn scan_system_cleaner() -> Result<cleaner::CleanerScanReport, String> {
    tokio::task::spawn_blocking(cleaner::scan_system_cleaner)
        .await
        .map_err(|err| format!("system cleaner scan failed: {err}"))?
}

#[tauri::command]
pub async fn run_system_cleaner(
    item_ids: Vec<String>,
) -> Result<cleaner::CleanerRunReport, String> {
    tokio::task::spawn_blocking(move || cleaner::run_system_cleaner(&item_ids))
        .await
        .map_err(|err| format!("system cleaner run failed: {err}"))?
}

#[tauri::command]
pub async fn restart_docker_desktop() -> Result<(), String> {
    tokio::task::spawn_blocking(cleaner::restart_docker_desktop)
        .await
        .map_err(|err| format!("restart docker desktop failed: {err}"))?
}

#[tauri::command]
pub fn list_clients(state: State<'_, AppState>) -> Result<Vec<db::ClientRecord>, String> {
    state
        .db
        .list_clients()
        .map_err(|err| format!("failed to list clients: {err}"))
}

const VALID_REMOTE_TOOLS: [&str; 6] = ["rustdesk", "hoptodesk", "anydesk", "vnc", "rdp", "ssh"];
const VALID_PROJECT_STATUSES: [&str; 5] = ["lead", "active", "waiting", "review", "done"];
const VALID_PROJECT_PRIORITIES: [&str; 4] = ["low", "normal", "high", "urgent"];

#[tauri::command]
pub fn save_client(
    state: State<'_, AppState>,
    input: db::ClientInput,
) -> Result<db::ClientRecord, String> {
    if input.name.trim().is_empty() {
        return Err("Müşteri / firma adı boş olamaz.".to_string());
    }
    let normalized_tool = input.remote_tool.trim().to_ascii_lowercase();
    if !VALID_REMOTE_TOOLS.contains(&normalized_tool.as_str()) {
        return Err(format!(
            "Desteklenmeyen uzak bağlantı aracı: '{}'. Geçerli değerler: rustdesk, hoptodesk, anydesk, vnc, rdp, ssh.",
            input.remote_tool.trim()
        ));
    }
    state
        .db
        .save_client(&input)
        .map_err(|err| format!("failed to save client: {err}"))
}

#[tauri::command]
pub fn delete_client(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    state
        .db
        .delete_client(id)
        .map_err(|err| format!("failed to delete client: {err}"))
}

#[tauri::command]
pub async fn connect_remote_client(state: State<'_, AppState>, id: i64) -> Result<String, String> {
    let client = state
        .db
        .get_client(id)
        .map_err(|err| format!("failed to load client: {err}"))?
        .ok_or_else(|| "Müşteri bulunamadı.".to_string())?;

    let uri = clients::build_remote_uri(&client.remote_tool, &client.remote_id)?;
    let uri_clone = uri.clone();
    tokio::task::spawn_blocking(move || clients::launch_remote_uri(&uri_clone))
        .await
        .map_err(|err| format!("remote launch task failed: {err}"))??;

    let _ = state.db.touch_client_connected(id);
    Ok(uri)
}

#[tauri::command]
pub fn list_client_projects(
    state: State<'_, AppState>,
) -> Result<Vec<db::ClientProjectRecord>, String> {
    state
        .db
        .list_client_projects()
        .map_err(|err| format!("failed to list client projects: {err}"))
}

#[tauri::command]
pub fn save_client_project(
    state: State<'_, AppState>,
    input: db::ClientProjectInput,
) -> Result<db::ClientProjectRecord, String> {
    if input.title.trim().is_empty() {
        return Err("Proje adı boş olamaz.".to_string());
    }
    let normalized_status = input.status.trim().to_ascii_lowercase();
    if !VALID_PROJECT_STATUSES.contains(&normalized_status.as_str()) {
        return Err(format!(
            "Geçersiz proje durumu: '{}'. Geçerli değerler: lead, active, waiting, review, done.",
            input.status.trim()
        ));
    }
    let normalized_priority = input.priority.trim().to_ascii_lowercase();
    if !VALID_PROJECT_PRIORITIES.contains(&normalized_priority.as_str()) {
        return Err(format!(
            "Geçersiz öncelik seviyesi: '{}'. Geçerli değerler: low, normal, high, urgent.",
            input.priority.trim()
        ));
    }
    let trimmed_local_path = input.local_path.trim();
    if !trimmed_local_path.is_empty() {
        let existing_projects = state
            .db
            .list_client_projects()
            .map_err(|err| format!("failed to check local_path conflict: {err}"))?;
        if let Some(conflict) = existing_projects
            .into_iter()
            .find(|p| p.local_path.trim() == trimmed_local_path && Some(p.id) != input.id)
        {
            return Err(format!(
                "Bu yerel klasör ('{trimmed_local_path}') zaten '{}' projesine bağlı. Aynı klasör birden fazla projeye atanamaz.",
                conflict.title
            ));
        }
    }
    state
        .db
        .save_client_project(&input)
        .map_err(|err| format!("failed to save client project: {err}"))
}

#[tauri::command]
pub fn delete_client_project(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    state
        .db
        .delete_client_project(id)
        .map_err(|err| format!("failed to delete client project: {err}"))
}

pub const FLOATING_HUD_LABEL: &str = "telemetry-hud";
pub const FLOATING_HUD_EVENT: &str = "floating-hud-changed";

pub fn open_or_close_floating_hud(app: &tauri::AppHandle, enabled: bool) -> Result<bool, String> {
    use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

    if !enabled {
        if let Some(win) = app.get_webview_window(FLOATING_HUD_LABEL) {
            let _ = win.close();
        }
        return Ok(false);
    }

    if let Some(win) = app.get_webview_window(FLOATING_HUD_LABEL) {
        let _ = win.show();
        let _ = win.set_always_on_top(true);
        return Ok(true);
    }

    let hud_width = 980.0_f64;
    let hud_height = 40.0_f64;

    let mut builder = WebviewWindowBuilder::new(
        app,
        FLOATING_HUD_LABEL,
        WebviewUrl::App("index.html#hud".into()),
    )
    .title("AffeXDesk HUD")
    .inner_size(hud_width, hud_height)
    .decorations(false)
    .resizable(false)
    .always_on_top(true)
    .visible_on_all_workspaces(true)
    .skip_taskbar(true)
    .focused(false);

    if let Ok(Some(monitor)) = app.primary_monitor() {
        let scale = monitor.scale_factor();
        let screen_w = monitor.size().width as f64 / scale;
        let x = ((screen_w - hud_width) / 2.0).max(16.0);
        let y = if cfg!(target_os = "macos") {
            34.0
        } else {
            10.0
        };
        builder = builder.position(x, y);
    }

    builder
        .build()
        .map_err(|err| format!("Üst telemetri bandı açılamadı: {err}"))?;

    Ok(true)
}

#[tauri::command]
pub fn set_floating_hud(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<bool, String> {
    use tauri::Emitter;
    let active = open_or_close_floating_hud(&app, enabled)?;
    let _ = state.db.set_setting(
        "floating_hud_enabled",
        if active { "true" } else { "false" },
    );
    // The HUD can be closed from its own window; tell the main window so its button follows.
    let _ = app.emit(FLOATING_HUD_EVENT, active);
    Ok(active)
}

#[tauri::command]
pub fn get_floating_hud_status(app: tauri::AppHandle) -> bool {
    use tauri::Manager;
    app.get_webview_window(FLOATING_HUD_LABEL).is_some()
}

#[tauri::command]
pub fn focus_main_window(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
    Ok(())
}

const DEVOPS_RULES_SETTING_KEY: &str = "devops_rules_config_json";

#[tauri::command]
pub fn get_devops_rules_config(
    state: State<'_, AppState>,
) -> Result<workspace::audit::DevOpsRulesConfig, String> {
    let raw = state
        .db
        .get_setting(DEVOPS_RULES_SETTING_KEY)
        .map_err(|err| format!("failed to read devops rules config: {err}"))?;
    match raw {
        Some(json) if !json.trim().is_empty() => serde_json::from_str(&json)
            .map_err(|err| format!("invalid devops rules config json: {err}")),
        _ => Ok(workspace::audit::DevOpsRulesConfig::default()),
    }
}

#[tauri::command]
pub fn save_devops_rules_config(
    state: State<'_, AppState>,
    config: workspace::audit::DevOpsRulesConfig,
) -> Result<workspace::audit::DevOpsRulesConfig, String> {
    let json = serde_json::to_string(&config)
        .map_err(|err| format!("failed to serialize devops rules config: {err}"))?;
    state
        .db
        .set_setting(DEVOPS_RULES_SETTING_KEY, &json)
        .map_err(|err| format!("failed to save devops rules config: {err}"))?;
    Ok(config)
}

#[tauri::command]
pub async fn audit_project_rules(
    state: State<'_, AppState>,
    project_path: String,
) -> Result<workspace::audit::ProjectAuditReport, String> {
    let config = state
        .db
        .get_setting(DEVOPS_RULES_SETTING_KEY)
        .ok()
        .flatten()
        .and_then(|json| serde_json::from_str::<workspace::audit::DevOpsRulesConfig>(&json).ok())
        .unwrap_or_default();
    tokio::task::spawn_blocking(move || {
        workspace::audit::audit_project_with_config(&project_path, &config)
    })
    .await
    .map_err(|err| format!("project audit task failed: {err}"))?
}

#[tauri::command]
pub async fn get_audio_playback_status() -> Result<telemetry::AudioPlaybackStatus, String> {
    tokio::task::spawn_blocking(telemetry::detect_audio_playback)
        .await
        .map_err(|err| format!("audio status check failed: {err}"))
}

#[tauri::command]
pub async fn apply_project_rule_fix(
    project_path: String,
    fix_action: String,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        workspace::audit::apply_project_rule_fix(&project_path, &fix_action)
    })
    .await
    .map_err(|err| format!("project rule fix task failed: {err}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::{MemoryStore, SecretStore};

    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn tokens_are_masked_in_the_settings_view_and_never_returned() {
        let db = Database::open_in_memory().expect("db");
        let store = MemoryStore::default();
        store.set("github_token", "ghp_secret").unwrap();
        db.set_setting("default_ide", "cursor").unwrap();

        let view = settings_view(&db, &store).expect("view");

        assert_eq!(view["github_token"], SECRET_MASK_SENTINEL);
        assert!(!view.contains_key("gitlab_token"));
        assert_eq!(view["default_ide"], "cursor");
        assert!(!view.values().any(|v| v.contains("ghp_secret")));
    }

    #[test]
    fn saving_the_mask_sentinel_keeps_the_stored_token() {
        let db = Database::open_in_memory().expect("db");
        let store = MemoryStore::default();
        store.set("github_token", "ghp_secret").unwrap();

        store_settings(
            &db,
            &store,
            map(&[
                ("github_token", SECRET_MASK_SENTINEL),
                ("default_ide", "code"),
            ]),
        )
        .expect("save");

        assert_eq!(
            store.get("github_token").unwrap().as_deref(),
            Some("ghp_secret")
        );
        assert_eq!(
            db.get_setting("default_ide").unwrap().as_deref(),
            Some("code")
        );
    }

    #[test]
    fn a_new_token_goes_to_the_keychain_not_the_database() {
        let db = Database::open_in_memory().expect("db");
        let store = MemoryStore::default();

        store_settings(&db, &store, map(&[("gitlab_token", "glpat-new")])).expect("save");

        assert_eq!(
            store.get("gitlab_token").unwrap().as_deref(),
            Some("glpat-new")
        );
        assert_eq!(db.get_setting("gitlab_token").unwrap(), None);
    }

    #[test]
    fn an_invalid_value_stops_the_whole_save() {
        let db = Database::open_in_memory().expect("db");
        let store = MemoryStore::default();

        let result = store_settings(
            &db,
            &store,
            map(&[
                ("default_ide", "code"),
                ("social_mcp_url", "http://evil.example.com"),
            ]),
        );

        assert!(result.is_err());
        assert_eq!(db.get_setting("default_ide").unwrap(), None);
    }
}
