//! Keeps the command list in lib.rs, the app manifest in build.rs and the window capabilities in
//! sync, and checks that the telemetry HUD window can only call the commands it needs.

use std::collections::BTreeSet;
use std::fs;

const HUD_COMMANDS: [&str; 3] = [
    "get_system_metrics",
    "focus_main_window",
    "set_floating_hud",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn handler_commands() -> BTreeSet<String> {
    let lib = read("src/lib.rs");
    let start = lib.find("generate_handler![").expect("generate_handler");
    let body = &lib[start..lib[start..].find(']').map(|i| start + i).expect("end")];
    body.lines()
        .filter_map(|l| l.trim().strip_prefix("commands::"))
        .map(|l| l.trim_end_matches(',').to_string())
        .collect()
}

fn manifest_commands() -> BTreeSet<String> {
    let build = read("build.rs");
    build
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"'))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect()
}

fn capability(path: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let json: serde_json::Value = serde_json::from_str(&read(path)).expect("json");
    let strings = |key: &str| -> BTreeSet<String> {
        json[key]
            .as_array()
            .expect(key)
            .iter()
            .map(|v| v.as_str().expect("str").to_string())
            .collect()
    };
    (strings("windows"), strings("permissions"))
}

fn allow(command: &str) -> String {
    format!("allow-{}", command.replace('_', "-"))
}

#[test]
fn every_registered_command_is_in_the_app_manifest() {
    assert_eq!(handler_commands(), manifest_commands());
}

#[test]
fn main_window_may_call_every_command() {
    let (windows, perms) = capability("capabilities/main.json");
    assert_eq!(windows, BTreeSet::from(["main".to_string()]));
    for command in handler_commands() {
        assert!(perms.contains(&allow(&command)), "main lacks {command}");
    }
}

#[test]
fn hud_window_may_only_call_its_own_commands() {
    let (windows, perms) = capability("capabilities/hud.json");
    assert_eq!(windows, BTreeSet::from(["telemetry-hud".to_string()]));
    let app_perms: BTreeSet<String> = perms
        .iter()
        .filter(|p| p.starts_with("allow-"))
        .cloned()
        .collect();
    let expected: BTreeSet<String> = HUD_COMMANDS.iter().map(|c| allow(c)).collect();
    assert_eq!(app_perms, expected);
}

#[test]
fn csp_blocks_remote_images_and_injection_vectors() {
    let conf: serde_json::Value = serde_json::from_str(&read("tauri.conf.json")).expect("json");
    let csp = conf["app"]["security"]["csp"].as_str().expect("csp");
    assert!(!csp.contains("https:"), "no blanket https: sources");
    assert!(!csp.contains("asset:"), "no asset: protocol");
    for directive in ["base-uri 'none'", "form-action 'none'", "object-src 'none'"] {
        assert!(csp.contains(directive), "missing {directive}");
    }
}
