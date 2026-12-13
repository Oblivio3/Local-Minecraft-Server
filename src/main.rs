use eframe::egui;
use serde::{Deserialize, Serialize};
mod server;
#[cfg(target_os = "windows")]
mod browser;
use server::ServerProcess;

#[derive(Clone, Copy)]
struct Palette {
    window: egui::Color32,
    sidebar: egui::Color32,
    panel: egui::Color32,
    field: egui::Color32,
    text: egui::Color32,
    muted: egui::Color32,
    accent: egui::Color32,
    accent2: egui::Color32,
    border: egui::Color32,
    success: egui::Color32,
    danger: egui::Color32,
}

impl Palette {
    fn midnight() -> Self {
        Self {
            window: egui::Color32::from_rgb(8, 9, 14), sidebar: egui::Color32::from_rgb(14, 16, 24),
            panel: egui::Color32::from_rgb(20, 22, 32), field: egui::Color32::from_rgb(27, 30, 43),
            text: egui::Color32::from_rgb(244, 245, 250), muted: egui::Color32::from_rgb(154, 160, 180),
            accent: egui::Color32::from_rgb(123, 104, 238), accent2: egui::Color32::from_rgb(219, 70, 239),
            border: egui::Color32::from_rgb(55, 52, 82), success: egui::Color32::from_rgb(48, 168, 132),
            danger: egui::Color32::from_rgb(188, 66, 96),
        }
    }
    fn crimson() -> Self {
        Self {
            window: egui::Color32::from_rgb(12, 7, 11), sidebar: egui::Color32::from_rgb(22, 11, 20),
            panel: egui::Color32::from_rgb(34, 15, 28), field: egui::Color32::from_rgb(48, 22, 39),
            text: egui::Color32::from_rgb(252, 240, 247), muted: egui::Color32::from_rgb(181, 145, 166),
            accent: egui::Color32::from_rgb(190, 61, 123), accent2: egui::Color32::from_rgb(210, 78, 69),
            border: egui::Color32::from_rgb(91, 43, 73), success: egui::Color32::from_rgb(62, 171, 126),
            danger: egui::Color32::from_rgb(207, 55, 91),
        }
    }
    fn violet() -> Self {
        Self {
            window: egui::Color32::from_rgb(14, 9, 21), sidebar: egui::Color32::from_rgb(20, 12, 31),
            panel: egui::Color32::from_rgb(27, 17, 40), field: egui::Color32::from_rgb(37, 23, 52),
            text: egui::Color32::from_rgb(248, 239, 252), muted: egui::Color32::from_rgb(173, 153, 185),
            accent: egui::Color32::from_rgb(176, 83, 214), accent2: egui::Color32::from_rgb(215, 69, 150),
            border: egui::Color32::from_rgb(69, 43, 92), success: egui::Color32::from_rgb(60, 171, 126),
            danger: egui::Color32::from_rgb(190, 61, 96),
        }
    }
    fn ocean() -> Self {
        Self {
            window: egui::Color32::from_rgb(5, 17, 24), sidebar: egui::Color32::from_rgb(8, 25, 34),
            panel: egui::Color32::from_rgb(11, 34, 44), field: egui::Color32::from_rgb(16, 46, 58),
            text: egui::Color32::from_rgb(232, 247, 250), muted: egui::Color32::from_rgb(135, 174, 184),
            accent: egui::Color32::from_rgb(34, 193, 206), accent2: egui::Color32::from_rgb(45, 137, 205),
            border: egui::Color32::from_rgb(38, 80, 95), success: egui::Color32::from_rgb(49, 169, 125),
            danger: egui::Color32::from_rgb(190, 70, 94),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct ServerConfig {
    name: String,
    motd: String,
    software: String,
    version: String,
    bind_ip: String,
    port: u16,
    ram_gb: u16,
    max_players: u16,
    offline: bool,
    whitelist: bool,
    pvp: bool,
    eula: bool,
    rcon_port: u16,
    rcon_password: String,
    #[serde(default)]
    folder_name: String,
    folder: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            name: "Creative Server".into(), motd: "Creative adventures await".into(),
            software: "Paper".into(), version: "1.21.11".into(), bind_ip: "0.0.0.0".into(),
            port: 25565, ram_gb: 4, max_players: 20, offline: false, whitelist: false,
            pvp: true, eula: true,
            rcon_port: 25575,
            rcon_password: String::new(),
            folder_name: "server-data-1".into(),
            folder: "servers/server-data-1".into(),
        }
    }
}

const MINECRAFT_RELEASES: &[&str] = &[
    "26.4", "26.3", "26.2", "26.1.2", "26.1.1", "26.1",
    "1.21.11", "1.21.10", "1.21.9", "1.21.8", "1.21.7", "1.21.6", "1.21.5", "1.21.4", "1.21.3", "1.21.2", "1.21.1", "1.21",
    "1.20.6", "1.20.5", "1.20.4", "1.20.3", "1.20.2", "1.20.1", "1.20",
    "1.19.4", "1.19.3", "1.19.2", "1.19.1", "1.19",
    "1.18.2", "1.18.1", "1.18",
    "1.17.1", "1.17",
    "1.16.5", "1.16.4", "1.16.3", "1.16.2", "1.16.1", "1.16",
    "1.15.2", "1.15.1", "1.15",
    "1.14.4", "1.14.3", "1.14.2", "1.14.1", "1.14",
    "1.13.2", "1.13.1", "1.13",
    "1.12.2", "1.12.1", "1.12",
    "1.11.2", "1.11.1", "1.11",
    "1.10.2", "1.10.1", "1.10",
    "1.9.4", "1.9.3", "1.9.2", "1.9.1", "1.9",
    "1.8.9", "1.8.8", "1.8.7", "1.8.6", "1.8.5", "1.8.4", "1.8.3", "1.8.2", "1.8.1", "1.8",
    "1.7.10",
];

struct App {
    config: ServerConfig,
    palette_index: usize,
    tab: usize,
    running: bool,
    console: Vec<String>,
    console_scroll: bool,
    console_input: String,
    server_selected: String,
    process: ServerProcess,
    log_rx: Option<std::sync::mpsc::Receiver<String>>,
    network_help: bool,
    servers: Vec<(String, ServerConfig)>,
    #[cfg(target_os = "windows")]
    modrinth_webview: Option<wry::WebView>,
    #[cfg(target_os = "windows")]
    modrinth_web_context: Option<wry::WebContext>,
    modrinth_address: String,
    modrinth_error: Option<String>,
    #[cfg(target_os = "windows")]
    modrinth_download_dir: std::sync::Arc<std::sync::Mutex<std::path::PathBuf>>,
    #[cfg(target_os = "windows")]
    modrinth_download_rx: Option<std::sync::mpsc::Receiver<browser::DownloadEvent>>,
    #[cfg(target_os = "windows")]
    modrinth_download_status: String,
    delete_confirmation: Option<(String, String)>,
    public_exposure: bool,
}

impl Default for App {
    fn default() -> Self {
        if let Some((servers, config)) = App::load_server_store() {
            let selected = servers[0].0.clone();
            let download_dir = App::server_folder_path(&config.folder).join("mods");
            return Self {
                config,
                palette_index: 2,
                tab: 0,
                running: false,
                console: vec![
                    "[Studio] Minecraft Server Studio ready.".into(),
                    "[Studio] Saved servers loaded.".into(),
                ],
                console_scroll: true,
                console_input: String::new(),
                server_selected: selected,
                process: ServerProcess::default(),
                log_rx: None,
                public_exposure: false,
                network_help: false,
                servers,
                #[cfg(target_os = "windows")]
                modrinth_webview: None,
                #[cfg(target_os = "windows")]
                modrinth_web_context: None,
                modrinth_address: "https://modrinth.com/mods".into(),
                modrinth_error: None,
                #[cfg(target_os = "windows")]
                modrinth_download_dir: std::sync::Arc::new(std::sync::Mutex::new(download_dir)),
                #[cfg(target_os = "windows")]
                modrinth_download_rx: None,
                #[cfg(target_os = "windows")]
                modrinth_download_status: "Mod JAR downloads go to the selected server's mods folder.".into(),
                delete_confirmation: None,
            };
        }

        Self {
            config: ServerConfig::default(), palette_index: 2, tab: 0, running: false,
            console: vec![
                "[Studio] Minecraft Server Studio ready.".into(),
                "[Studio] Select a server software, version, and folder to begin.".into(),
            ],
            console_scroll: true,
            console_input: String::new(),
            server_selected: "Creative Server".into(),
            process: ServerProcess::default(),
            log_rx: None,
            public_exposure: false,
            network_help: false,
            servers: vec![("Creative Server".to_string(), ServerConfig::default())],
            #[cfg(target_os = "windows")]
            modrinth_webview: None,
            #[cfg(target_os = "windows")]
            modrinth_web_context: None,
            modrinth_address: "https://modrinth.com/mods".into(),
            modrinth_error: None,
            #[cfg(target_os = "windows")]
            modrinth_download_dir: std::sync::Arc::new(std::sync::Mutex::new(
                App::data_root().join("servers/server-data-1/mods"),
            )),
            #[cfg(target_os = "windows")]
            modrinth_download_rx: None,
            #[cfg(target_os = "windows")]
            modrinth_download_status: "Mod JAR downloads go to the selected server's mods folder.".into(),
            delete_confirmation: None,
        }
    }
}

fn palette(app: &App) -> Palette {
    match app.palette_index {
        0 => Palette::midnight(),
        1 => Palette::crimson(),
        2 => Palette::violet(),
        _ => Palette::ocean(),
    }
}

fn apply_theme(ctx: &egui::Context, p: Palette) {
    let mut visual = egui::Visuals::dark();
    visual.window_fill = p.window;
    visual.panel_fill = p.panel;
    visual.extreme_bg_color = p.field;
    visual.faint_bg_color = p.panel;
    visual.window_stroke = egui::Stroke::new(1.0_f32, p.border);
    visual.widgets.noninteractive.bg_fill = p.field;
    visual.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
    visual.widgets.inactive.bg_fill = p.field;
    visual.widgets.inactive.weak_bg_fill = p.sidebar;
    visual.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
    visual.widgets.hovered.bg_fill = p.accent;
    visual.widgets.hovered.fg_stroke = egui::Stroke::new(1.2_f32, p.text);
    visual.widgets.active.bg_fill = p.accent2;
    visual.widgets.active.fg_stroke = egui::Stroke::new(1.2_f32, p.text);
    visual.selection.bg_fill = p.accent.linear_multiply(0.75);
    visual.selection.stroke = egui::Stroke::new(1.0_f32, p.accent2);
    ctx.set_visuals(visual);
}

fn exposure_helper() -> Option<std::path::PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()?
        .parent()?
        .to_path_buf();
    let cmd = exe_dir.join("exposure-launcher.cmd");
    cmd.exists().then_some(cmd)
}

fn run_exposure_action(action: &str) -> Result<String, String> {
    let cmd = exposure_helper().ok_or_else(|| "exposure-launcher.cmd not found beside the executable".to_string())?;
    let script = cmd.with_file_name("exposure.ps1");

    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-ExecutionPolicy", "Bypass",
            "-Command",
            &format!(
                "Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{}','{}'",
                script.display(), action
            ),
        ])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(action.to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

impl App {
    fn data_root() -> std::path::PathBuf {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            return std::path::PathBuf::from(local_app_data).join("MinecraftServerStudio");
        }
        if let Some(roaming_app_data) = std::env::var_os("APPDATA") {
            return std::path::PathBuf::from(roaming_app_data).join("MinecraftServerStudio");
        }
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")))
    }

    fn server_store_path() -> std::path::PathBuf {
        Self::data_root().join("servers.json")
    }

    fn server_folder_path(folder: &str) -> std::path::PathBuf {
        let configured = std::path::PathBuf::from(folder);
        if configured.is_absolute() { configured } else { Self::data_root().join(configured) }
    }

    fn legacy_roots() -> Vec<std::path::PathBuf> {
        let mut roots = Vec::new();
        if let Ok(cwd) = std::env::current_dir() { roots.push(cwd); }
        if let Ok(exe) = std::env::current_exe() {
            let mut parent = exe.parent().map(|p| p.to_path_buf());
            for _ in 0..4 {
                if let Some(path) = parent {
                    roots.push(path.clone());
                    parent = path.parent().map(|p| p.to_path_buf());
                }
            }
        }
        roots.dedup();
        roots
    }

    fn legacy_folder_path(folder: &str, roots: &[std::path::PathBuf]) -> std::path::PathBuf {
        let configured = std::path::PathBuf::from(folder);
        if configured.is_absolute() { return configured; }
        for root in roots {
            let candidate = root.join(&configured);
            if candidate.exists() { return candidate; }
        }
        Self::server_folder_path(folder)
    }

    fn save_server_store(&mut self) {
        let path = Self::server_store_path();
        let result = std::fs::create_dir_all(Self::data_root())
            .and_then(|_| serde_json::to_string_pretty(&self.servers)
                .map_err(std::io::Error::other)
                .and_then(|json| std::fs::write(&path, json)));
        if let Err(e) = result {
            self.log(format!("[Studio] Could not save server profiles: {}", e));
        }
    }

    fn load_server_store() -> Option<(Vec<(String, ServerConfig)>, ServerConfig)> {
        let destination = Self::server_store_path();
        let roots = Self::legacy_roots();
        let mut servers: Vec<(String, ServerConfig)> = if destination.exists() {
            let json = std::fs::read_to_string(&destination).ok()?;
            serde_json::from_str(&json).ok()?
        } else {
            Vec::new()
        };
        let mut changed = false;

        for root in &roots {
            let legacy_path = root.join("servers.json");
            if !legacy_path.exists() || legacy_path == destination { continue; }
            let Ok(json) = std::fs::read_to_string(&legacy_path) else { continue; };
            let Ok(mut legacy_servers) = serde_json::from_str::<Vec<(String, ServerConfig)>>(&json) else { continue; };
            for (legacy_name, mut config) in legacy_servers.drain(..) {
                if config.folder.trim().is_empty() {
                    config.folder = format!("servers/{}", legacy_name);
                }
                let folder = Self::legacy_folder_path(&config.folder, &roots);
                let duplicate_folder = servers.iter().any(|(_, existing)| {
                    Self::server_folder_path(&existing.folder) == folder
                });
                if duplicate_folder { continue; }

                let mut name = legacy_name.clone();
                if servers.iter().any(|(existing, _)| existing == &name) {
                    name = format!("{} (Imported)", legacy_name);
                    let mut suffix = 2;
                    while servers.iter().any(|(existing, _)| existing == &name) {
                        name = format!("{} (Imported {})", legacy_name, suffix);
                        suffix += 1;
                    }
                }
                config.name = name.clone();
                config.folder = folder.to_string_lossy().into_owned();
                servers.push((name, config));
                changed = true;
            }
        }

        for (_, config) in &mut servers {
            if config.folder.trim().is_empty() {
                config.folder = "servers/server-data-1".into();
                changed = true;
            }
            let folder = Self::server_folder_path(&config.folder);
            let normalized = folder.to_string_lossy().into_owned();
            if config.folder != normalized {
                config.folder = normalized;
                changed = true;
            }
            if config.folder_name.trim().is_empty() {
                config.folder_name = folder.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "server-data".into());
                changed = true;
            }
        }
        if servers.is_empty() { return None; }

        if changed || !destination.exists() {
            if let Ok(json) = serde_json::to_string_pretty(&servers) {
                let _ = std::fs::create_dir_all(Self::data_root());
                let _ = std::fs::write(&destination, json);
            }
        }
        let first = servers[0].1.clone();
        Some((servers, first))
    }

    fn next_server_folder_name(&self) -> String {
        let server_root = Self::data_root().join("servers");
        for number in 1u64.. {
            let folder_name = format!("server-data-{}", number);
            let absolute = server_root.join(&folder_name);
            let profile_uses_it = self.servers.iter().any(|(_, config)| {
                Self::server_folder_path(&config.folder) == absolute
            });
            if !profile_uses_it && !absolute.exists() {
                return folder_name;
            }
        }
        unreachable!("u64 server folder IDs exhausted")
    }

    fn sanitize_folder_name(name: &str) -> Option<String> {
        let safe: String = name.trim().chars()
            .take(64)
            .map(|c| if c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { '_' })
            .collect();
        let safe = safe.trim_matches(|c: char| matches!(c, ' ' | '.' | '_' | '-')).to_string();
        if safe.is_empty() || safe == "." || safe == ".." { return None; }
        let upper = safe.to_ascii_uppercase();
        if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9" | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9") {
            return Some(format!("_{}", safe));
        }
        Some(safe)
    }

    fn apply_folder_name(&mut self) {
        if self.running {
            self.log("[Studio] Stop the server before changing its folder name.");
            return;
        }
        let Some(folder_name) = Self::sanitize_folder_name(&self.config.folder_name) else {
            self.log("[Studio] Enter a valid folder name (letters, numbers, spaces, dots, _ or -).");
            return;
        };
        let current = Self::server_folder_path(&self.config.folder);
        let destination = Self::data_root().join("servers").join(&folder_name);
        if current == destination {
            self.config.folder_name = folder_name;
            self.save_selected_server();
            self.log("[Studio] Folder name saved; the folder is unchanged.");
            return;
        }
        if destination.exists() {
            self.log(format!("[Studio] Folder '{}' already exists; choose a different name.", folder_name));
            return;
        }
        if let Err(error) = std::fs::create_dir_all(destination.parent().unwrap_or(&destination)) {
            self.log(format!("[Studio] Could not prepare the new folder location: {}", error));
            return;
        }
        if current.exists() {
            if let Err(error) = std::fs::rename(&current, &destination) {
                self.log(format!("[Studio] Could not rename the server folder; original files were left in place: {}", error));
                return;
            }
        } else if let Err(error) = std::fs::create_dir_all(&destination) {
            self.log(format!("[Studio] Could not create the server folder: {}", error));
            return;
        }
        self.config.folder_name = folder_name;
        self.config.folder = destination.to_string_lossy().into_owned();
        self.save_selected_server();
        #[cfg(target_os = "windows")]
        self.update_modrinth_download_dir();
        self.log(format!("[Studio] Server folder renamed to {}", destination.display()));
    }

    fn next_server_name(&self) -> String {
        for number in 1u64.. {
            let candidate = format!("Server {}", number);
            if !self.servers.iter().any(|(name, _)| name == &candidate) {
                return candidate;
            }
        }
        unreachable!("u64 server profile names exhausted")
    }

    #[cfg(target_os = "windows")]
    fn update_modrinth_download_dir(&self) {
        let path = Self::server_folder_path(&self.config.folder).join("mods");
        if let Ok(mut directory) = self.modrinth_download_dir.lock() {
            *directory = path;
        }
    }

    fn set_public_exposure(&mut self, enabled: bool) {
        match run_exposure_action(if enabled { "enable" } else { "disable" }) {
            Ok(_) => {
                self.public_exposure = enabled;
                self.log(if enabled {
                    "[Firewall] Temporary TCP 25565 public rule enabled."
                } else {
                    "[Firewall] Temporary TCP 25565 public rule removed."
                });
            }
            Err(error) => self.log(format!("[Firewall] {}", error)),
        }
    }

    fn save_selected_server(&mut self) {
        let name = self.config.name.clone();
        if let Some((saved_name, saved_config)) = self.servers.iter_mut().find(|(n, _)| n == &self.server_selected) {
            *saved_name = name.clone();
            *saved_config = self.config.clone();
            self.server_selected = name;
        }
        self.save_server_store();
    }

    fn remove_server_profile(&mut self, name: &str, folder: &str) {
        if self.servers.len() <= 1 {
            self.log("[Studio] The last server profile cannot be removed.");
            return;
        }
        if self.running && self.server_selected == name {
            self.log("[Studio] Stop the selected server before removing its profile.");
            return;
        }
        let Some(index) = self.servers.iter()
            .position(|(saved_name, config)| saved_name == name && config.folder == folder)
        else {
            self.log("[Studio] That server profile is no longer in the list.");
            return;
        };
        let removed = self.servers.remove(index);
        if removed.0 == self.server_selected {
            let next = index.min(self.servers.len() - 1);
            let (next_name, next_config) = self.servers[next].clone();
            self.server_selected = next_name;
            self.config = next_config;
        }
        self.save_server_store();
        let folder_path = Self::server_folder_path(&removed.1.folder);
        self.log(format!("[Studio] Removed profile '{}'; kept all server files at {}.", removed.0, folder_path.display()));
    }

    fn log(&mut self, line: impl Into<String>) {
        self.console.push(line.into());
        if self.console.len() > 2000 { self.console.remove(0); }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.public_exposure {
            let _ = run_exposure_action("disable");
        }
        self.process.stop();
        #[cfg(target_os = "windows")]
        {
            self.modrinth_webview.take();
            self.modrinth_web_context.take();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let lines: Vec<String> = if let Some(rx) = &self.log_rx {
            rx.try_iter().collect()
        } else {
            Vec::new()
        };
        for line in lines { self.log(format!("[Server] {}", line)); }

        #[cfg(target_os = "windows")]
        {
            self.update_modrinth_download_dir();
            let events: Vec<browser::DownloadEvent> = self.modrinth_download_rx.as_ref()
                .map(|rx| rx.try_iter().collect())
                .unwrap_or_default();
            for event in events {
                match event {
                    browser::DownloadEvent::Started { filename, path } => {
                        self.modrinth_download_status = format!("Downloading {} to {}", filename, path.display());
                    }
                    browser::DownloadEvent::Finished { filename, path: Some(path), success: true } => {
                        self.modrinth_download_status = format!("Downloaded {} to {}", filename, path.display());
                        self.log(format!("[Modrinth] {}", self.modrinth_download_status));
                    }
                    browser::DownloadEvent::Finished { filename, path: Some(path), success: false } => {
                        self.modrinth_download_status = format!("Download failed: {} ({})", filename, path.display());
                        self.log(format!("[Modrinth] {}", self.modrinth_download_status));
                    }
                    browser::DownloadEvent::Finished { filename, path: None, success: true } => {
                        self.modrinth_download_status = format!("Download completed: {}", filename);
                    }
                    browser::DownloadEvent::Finished { path: None, success: false, .. } => {}
                    browser::DownloadEvent::Rejected { filename, reason } => {
                        self.modrinth_download_status = format!("Blocked {}: {}", filename, reason);
                        self.log(format!("[Modrinth] {}", self.modrinth_download_status));
                    }
                }
            }
        }

        self.running = self.process.running();

        let p = palette(self);
        apply_theme(ctx, p);

        egui::TopBottomPanel::top("title").exact_height(64.0).show(ctx, |ui| {
            egui::Frame::new().fill(p.window).inner_margin(16.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("Minecraft Server Studio")
                        .size(20.0).color(p.text).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("theme")
                            .selected_text(["Midnight", "Crimson", "Violet", "Ocean"][self.palette_index])
                            .show_ui(ui, |ui| {
                                for (i, name) in ["Midnight", "Crimson", "Violet", "Ocean"].iter().enumerate() {
                                    ui.selectable_value(&mut self.palette_index, i, *name);
                                }
                            });
                    });
                });
            });
        });

        egui::SidePanel::left("servers").exact_width(232.0).show(ctx, |ui| {
            egui::Frame::new().fill(p.sidebar).inner_margin(16.0).show(ui, |ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("SERVERS").size(11.0).color(p.muted).strong());
                ui.add_space(8.0);

                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    let mut remove_profile: Option<(String, String)> = None;
                    for (name, saved_config) in &self.servers {
                        ui.horizontal(|ui| {
                            let selected = name == &self.server_selected;
                            let fill = if selected { p.accent } else { p.panel };
                            if ui.add(egui::Button::new(name.as_str()).fill(fill).min_size(egui::vec2(140.0, 42.0))).clicked() {
                                self.server_selected = name.clone();
                                self.config = saved_config.clone();
                                self.tab = 0;
                            }
                            let remove_enabled = !(self.running && name == &self.server_selected);
                            if ui.add_enabled(remove_enabled,
                                egui::Button::new("Remove").fill(p.danger).min_size(egui::vec2(56.0, 42.0)))
                                .on_hover_text("Removes this profile only; keeps its server folder and world files")
                                .clicked()
                            {
                                remove_profile = Some((name.clone(), saved_config.folder.clone()));
                            }
                        });
                    }

                    if let Some((name, folder)) = remove_profile {
                        if self.servers.len() <= 1 {
                            self.log("[Studio] The last server profile cannot be removed.");
                        } else if self.running && name == self.server_selected {
                            self.log("[Studio] Stop the selected server before removing its profile.");
                        } else {
                            self.delete_confirmation = Some((name, folder));
                        }
                    }
                });

                ui.add_space(8.0);
                if ui.add(egui::Button::new("+  New Server").fill(p.accent).min_size(egui::vec2(200.0, 38.0))).clicked() {
                    let mut draft = ServerConfig::default();
                    draft.name = self.next_server_name();
                    draft.folder_name = self.next_server_folder_name();
                    draft.folder = format!("servers/{}", draft.folder_name);

                    let folder = App::server_folder_path(&draft.folder);
                    let result = server::ensure_server_layout(
                        &folder,
                        &draft.motd,
                        &draft.bind_ip,
                        draft.port,
                        draft.rcon_port,
                        &draft.rcon_password,
                        draft.max_players,
                        draft.offline,
                        draft.whitelist,
                        draft.pvp,
                        &draft.software,
                    );

                    let name = draft.name.clone();
                    self.servers.push((name.clone(), draft.clone()));
                    self.server_selected = name;
                    self.config = draft;
                    self.save_server_store();
                    #[cfg(target_os = "windows")]
                    self.update_modrinth_download_dir();
                    match result {
                        Ok(_) => self.log(format!("[Studio] New server created at {}", folder.display())),
                        Err(e) => self.log(format!("[Studio] Server folder creation failed: {}", e)),
                    }
                }

                ui.add_space(12.0);
                let status = if self.running { "Running" } else { "Server stopped" };
                let status_color = if self.running { p.success } else { p.danger };
                ui.add(egui::Button::new(egui::RichText::new(status).color(p.text).strong())
                    .fill(status_color.linear_multiply(0.38)).min_size(egui::vec2(200.0, 36.0)));

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new("Start").fill(p.success).min_size(egui::vec2(92.0, 38.0))).clicked() {
                        if self.config.rcon_password.chars().count() < 4 {
                            self.log("[Studio] RCON password is required and must be at least 4 characters.");
                        } else if let Some(java) = server::find_java() {
                            let folder = App::server_folder_path(&self.config.folder);
                            let result = server::ensure_server_layout(
                                &folder, &self.config.motd, &self.config.bind_ip,
                                self.config.port, self.config.rcon_port,
                                &self.config.rcon_password, self.config.max_players,
                                self.config.offline, self.config.whitelist,
                                self.config.pvp, &self.config.software,
                            );
                            match result {
                                Ok(_) => {
                                    let (tx, rx) = std::sync::mpsc::channel();
                                    self.log_rx = Some(rx);
                                    match server::ensure_jar(&folder, &self.config.software, &self.config.version, &java) {
                                        Ok(launch) => match self.process.start(&folder, &java, &launch, self.config.ram_gb, tx) {
                                            Ok(_) => { self.running = true; self.log(format!("[Server] Starting {} {}...", self.config.software, self.config.version)); }
                                            Err(e) => self.log(format!("[Studio] Start failed: {}", e)),
                                        },
                                        Err(e) => self.log(format!("[Studio] JAR download failed: {}", e)),
                                    }
                                }
                                Err(e) => self.log(format!("[Studio] Could not prepare server: {}", e)),
                            }
                        } else {
                            self.log("[Studio] Java not found. Set JAVA_HOME or install the Minecraft Java runtime.");
                        }
                    }

                    if ui.add(egui::Button::new("Stop").fill(p.danger).min_size(egui::vec2(92.0, 38.0))).clicked() {
                        self.process.stop();
                        self.running = false;
                        if self.public_exposure { self.set_public_exposure(false); }
                        self.log("[Server] Server stopped.");
                    }
                });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut self.public_exposure, "Public exposure").changed() {
                            let enabled = self.public_exposure;
                            self.set_public_exposure(enabled);
                        }

                    });
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::Frame::new().fill(p.window).inner_margin(24.0).show(ui, |ui| {
                ui.heading(egui::RichText::new(&self.config.name).size(24.0).color(p.text).strong());
                ui.label(egui::RichText::new(&self.config.motd).color(p.muted));
                ui.add_space(12.0);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let tabs = ["General", "Server", "Network", "Mods & Files", "Modrinth Browser"];
                        for (i, name) in tabs.iter().enumerate() {
                            let fill = if self.tab == i { p.accent } else { p.panel };
                            if ui.add(egui::Button::new(*name).fill(fill).min_size(egui::vec2(118.0, 34.0))).clicked() {
                                self.tab = i;
                            }
                        }
                    });
                    ui.add_space(12.0);

                    egui::Frame::new().fill(p.panel).stroke(egui::Stroke::new(1.0_f32, p.border))
                        .inner_margin(18.0).corner_radius(12.0).show(ui, |ui| {
                        match self.tab {
                            0 => {
                                ui.label(egui::RichText::new("SERVER NAME").color(p.muted).strong());
                                let response = ui.add_sized([360.0, 32.0], egui::TextEdit::singleline(&mut self.config.name).background_color(p.field));
                                if response.changed() { self.save_selected_server(); }
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("SERVER FOLDER NAME (INDEPENDENT)").color(p.muted).strong());
                                ui.horizontal(|ui| {
                                    ui.add_sized([280.0, 32.0], egui::TextEdit::singleline(&mut self.config.folder_name)
                                        .hint_text("e.g. survival-world").background_color(p.field));
                                    if ui.add_enabled(!self.running, egui::Button::new("Apply folder name").fill(p.accent)).clicked() {
                                        self.apply_folder_name();
                                    }
                                });
                                ui.label(egui::RichText::new(format!("Current folder: {}", App::server_folder_path(&self.config.folder).display()))
                                    .size(11.0).color(p.muted));
                                ui.label(egui::RichText::new("Applying a new name moves the existing server folder; it does not delete its contents.")
                                    .size(11.0).color(p.muted));
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("SERVER DESCRIPTION / MOTD").color(p.muted).strong());
                                ui.add_sized([560.0, 32.0], egui::TextEdit::singleline(&mut self.config.motd).background_color(p.field));
                                ui.add_space(10.0);
                                ui.checkbox(&mut self.config.eula, "I agree to the Minecraft EULA");
                                ui.checkbox(&mut self.config.offline, "Offline mode");
                                ui.checkbox(&mut self.config.whitelist, "Enable whitelist");
                                ui.checkbox(&mut self.config.pvp, "Enable PvP");
                            }
                            1 => {
                                ui.horizontal(|ui| {
                                    egui::ComboBox::from_label("Server software")
                                        .selected_text(&self.config.software)
                                        .show_ui(ui, |ui| {
                                            for v in ["Vanilla", "Paper", "Spigot", "Fabric", "Forge"] {
                                                ui.selectable_value(&mut self.config.software, v.into(), v);
                                            }
                                        });
                                    egui::ComboBox::from_label("Minecraft version")
                                        .selected_text(&self.config.version)
                                        .show_ui(ui, |ui| {
                                            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                                                for version in MINECRAFT_RELEASES {
                                                    ui.selectable_value(&mut self.config.version, (*version).into(), *version);
                                                }
                                            });
                                        });
                                });
                                ui.add_space(12.0);
                                ui.add(egui::DragValue::new(&mut self.config.ram_gb).range(1..=64).suffix(" GB RAM"));
                                ui.add(egui::DragValue::new(&mut self.config.max_players).range(1..=500).suffix(" players"));
                            }
                            2 => {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new("NETWORK SETTINGS").color(p.text).strong());
                                    if ui.add(egui::Button::new("Help").fill(p.accent).min_size(egui::vec2(74.0, 30.0))).clicked() {
                                        self.network_help = !self.network_help;
                                    }
                                });

                                if self.network_help {
                                    egui::Frame::new().fill(p.field).stroke(egui::Stroke::new(1.0_f32, p.border))
                                        .inner_margin(12.0).corner_radius(8.0).show(ui, |ui| {
                                        ui.label(egui::RichText::new("Bind IP: 0.0.0.0 accepts LAN connections on every network adapter.").color(p.text));
                                        ui.label(egui::RichText::new("Server port: 25565 is the default Minecraft Java port.").color(p.text));
                                        ui.label(egui::RichText::new("LAN address: use 192.168.178.102:25565 on this network.").color(p.text));
                                        ui.label(egui::RichText::new("RCON port: 25575 is for server commands. Keep it local and never expose it publicly.").color(p.text));
                                        ui.label(egui::RichText::new("Public access: use Playit with a TCP tunnel to 127.0.0.1:25565. No router forwarding is required.").color(p.text));
                                        ui.label(egui::RichText::new("Proxy Protocol: leave disabled for a normal Minecraft Java server.").color(p.text));
                                        ui.label(egui::RichText::new("Firewall: only TCP 25565 should be allowed for Minecraft players.").color(p.text));
                                    });
                                    ui.add_space(8.0);
                                }

                                ui.label(egui::RichText::new("BIND IP").color(p.muted).strong());
                                ui.add_sized([220.0, 32.0], egui::TextEdit::singleline(&mut self.config.bind_ip).background_color(p.field));
                                ui.add_space(10.0);
                                ui.add(egui::DragValue::new(&mut self.config.port).range(1..=65535).prefix("Server port "));
                                ui.add_space(10.0);
                                ui.add(egui::DragValue::new(&mut self.config.rcon_port).range(1..=65535).prefix("RCON port "));
                                ui.label(egui::RichText::new("RCON PASSWORD").color(p.muted).strong());
                                ui.add_sized([220.0, 32.0], egui::TextEdit::singleline(&mut self.config.rcon_password)
                                    .password(true).background_color(p.field));
                                ui.label(egui::RichText::new("Server folder location").color(p.muted).strong());
                                ui.label(egui::RichText::new(App::server_folder_path(&self.config.folder).display().to_string())
                                    .size(12.0).color(p.text).monospace());
                            }
                            4 => {
                                ui.label(egui::RichText::new("Modrinth website").size(17.0).strong().color(p.text));
                                ui.label(egui::RichText::new("Browse the real Modrinth site here. Scroll the page normally; sign-in and project pages are handled by the site.").color(p.muted));
                                ui.colored_label(p.danger, "Downloads: only .jar files are routed to this server's mods folder. Use server-compatible mods only. Resource packs, shader packs, client-only mods, and .mrpack modpacks do not belong in a server mods folder; non-JAR downloads are blocked.");
                                #[cfg(target_os = "windows")]
                                ui.label(egui::RichText::new(&self.modrinth_download_status).size(11.0).color(p.muted));
                                let mut browser_action: Option<&str> = None;
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Back").fill(p.field)).clicked() { browser_action = Some("back"); }
                                    if ui.add(egui::Button::new("Forward").fill(p.field)).clicked() { browser_action = Some("forward"); }
                                    if ui.add(egui::Button::new("Reload").fill(p.field)).clicked() { browser_action = Some("reload"); }
                                    let response = ui.add_sized([ui.available_width() - 70.0, 30.0],
                                        egui::TextEdit::singleline(&mut self.modrinth_address).background_color(p.field));
                                    let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                    if ui.add(egui::Button::new("Go").fill(p.accent)).clicked() || enter {
                                        let address = self.modrinth_address.trim().to_string();
                                        let address = if address.starts_with("https://") || address.starts_with("http://") {
                                            address
                                        } else {
                                            format!("https://{}", address)
                                        };
                                        if address.starts_with("https://") || address.starts_with("http://") {
                                            self.modrinth_address = address;
                                            self.modrinth_error = None;
                                            browser_action = Some("load");
                                        } else {
                                            self.modrinth_error = Some("Only HTTP and HTTPS pages are supported.".into());
                                        }
                                    }
                                });
                                #[cfg(target_os = "windows")]
                                {
                                    if let Some(error) = &self.modrinth_error {
                                        ui.colored_label(p.danger, error);
                                        if ui.button("Retry browser initialization").clicked() {
                                            self.modrinth_error = None;
                                        }
                                    }
                                    let available = ui.available_size();
                                    let (rect, _) = ui.allocate_exact_size(available, egui::Sense::hover());
                                    if self.modrinth_webview.is_none() && self.modrinth_error.is_none() {
                                        match browser::create(
                                            &self.modrinth_address,
                                            browser::bounds(rect),
                                            std::sync::Arc::clone(&self.modrinth_download_dir),
                                            App::data_root().join("WebView2"),
                                        ) {
                                            Ok((webview, context, rx)) => {
                                                self.modrinth_webview = Some(webview);
                                                self.modrinth_web_context = Some(context);
                                                self.modrinth_download_rx = Some(rx);
                                            }
                                            Err(error) => self.modrinth_error = Some(error),
                                        }
                                    }
                                    if let Some(webview) = &self.modrinth_webview {
                                        let _ = webview.set_bounds(browser::bounds(rect));
                                        let _ = webview.set_visible(true);
                                        let action_result = match browser_action {
                                            Some("back") => webview.evaluate_script("history.back();"),
                                            Some("forward") => webview.evaluate_script("history.forward();"),
                                            Some("reload") => webview.reload(),
                                            Some("load") => webview.load_url(&self.modrinth_address),
                                            _ => Ok(()),
                                        };
                                        if let Err(error) = action_result {
                                            self.modrinth_error = Some(format!("Browser action failed: {}", error));
                                        }
                                    } else if let Some(error) = &self.modrinth_error {
                                        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER,
                                            format!("Unable to show Modrinth: {}", error),
                                            egui::FontId::proportional(15.0), p.text);
                                    }
                                }
                                #[cfg(not(target_os = "windows"))]
                                ui.label("The embedded Modrinth browser is available in the Windows build.");
                            }
                            _ => {
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Open mods folder").fill(p.accent).min_size(egui::vec2(160.0, 34.0))).clicked() {
                                        let folder = App::server_folder_path(&self.config.folder).join("mods");
                                        match std::process::Command::new("explorer.exe").arg(&folder).spawn() {
                                            Ok(_) => self.log(format!("[Studio] Opened mods folder: {}", folder.display())),
                                            Err(error) => self.log(format!("[Studio] Could not open mods folder: {}", error)),
                                        }
                                    }
                                    if ui.add(egui::Button::new("Open server folder").fill(p.panel).stroke(egui::Stroke::new(1.0_f32, p.border)).min_size(egui::vec2(160.0, 34.0))).clicked() {
                                        let folder = App::server_folder_path(&self.config.folder);
                                        match std::process::Command::new("explorer.exe").arg(&folder).spawn() {
                                            Ok(_) => self.log(format!("[Studio] Opened server folder: {}", folder.display())),
                                            Err(error) => self.log(format!("[Studio] Could not open server folder: {}", error)),
                                        }
                                    }
                                    if ui.add(egui::Button::new("Open Playit").fill(p.accent2).min_size(egui::vec2(160.0, 34.0))).clicked() {
                                        let playit = r"C:\Program Files\playit_gg\bin\playit-gui.exe";
                                        match std::process::Command::new(playit).spawn() {
                                            Ok(_) => self.log("[Studio] Opened Playit tunnel manager."),
                                            Err(error) => self.log(format!("[Studio] Could not open Playit: {}", error)),
                                        }
                                    }
                                });

                            }
                        }
                    });

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("SERVER CONSOLE").size(11.0).color(p.muted).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.checkbox(&mut self.console_scroll, "Auto-scroll");
                            if ui.add(egui::Button::new("Clear").fill(p.field).min_size(egui::vec2(70.0, 28.0))).clicked() {
                                self.console.clear();
                            }
                        });
                    });
                    egui::Frame::new().fill(p.field).stroke(egui::Stroke::new(1.0_f32, p.border)).inner_margin(10.0).corner_radius(10.0).show(ui, |ui| {
                        egui::ScrollArea::vertical().stick_to_bottom(self.console_scroll).max_height(170.0).show(ui, |scroll| {
                            for line in &self.console {
                                scroll.monospace(egui::RichText::new(line).color(p.text).monospace().size(13.0));
                            }
                        });

                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(">").color(p.accent2).strong().monospace());
                            let response = ui.add_sized(
                                [ui.available_width() - 72.0, 28.0],
                                egui::TextEdit::singleline(&mut self.console_input)
                                    .background_color(p.field)
                                    .text_color(p.text)
                                    .hint_text("Type a command..."),
                            );
                            let enter_pressed = response.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if ui.add(egui::Button::new("Run").fill(p.accent).min_size(egui::vec2(64.0, 28.0))).clicked() || enter_pressed {
                                let command = self.console_input.trim().to_string();
                                if !command.is_empty() {
                                    let response = match command.as_str() {
                                        "help" => "Commands: help, status, clear, theme midnight, theme crimson, theme violet, theme ocean, start, stop".to_string(),
                                        "status" => format!("Server: {} | Software: {} | Version: {} | {}",
                                            self.config.name, self.config.software, self.config.version,
                                            if self.running { "running" } else { "stopped" }),
                                        "clear" => { self.console.clear(); "Console cleared.".to_string() },
                                        "start" => {
                                            if self.config.eula { self.running = true; "Server start requested.".to_string() }
                                            else { "Accept the Minecraft EULA before starting.".to_string() }
                                        }
                                        "stop" => { self.process.stop(); self.running = false; "Server stopped.".to_string() }
                                        "theme midnight" => { self.palette_index = 0; "Theme changed to Midnight.".to_string() }
                                        "theme crimson" => { self.palette_index = 1; "Theme changed to Crimson.".to_string() }
                                        "theme violet" => { self.palette_index = 2; "Theme changed to Violet.".to_string() }
                                        "theme ocean" => { self.palette_index = 3; "Theme changed to Ocean.".to_string() }
                                        command if command.starts_with('/') || matches!(
                                            command.split_whitespace().next(),
                                            Some("give"|"op"|"deop"|"gamemode"|"time"|"weather"|"tp"|"teleport"|"whitelist"|"kick"|"ban"|"pardon"|"say"|"title"|"effect"|"summon"|"kill"|"gamerule"|"difficulty"|"seed"|"list")
                                        ) => {
                                            let mc_command = command.trim_start_matches('/');
                                            match server::rcon("127.0.0.1", self.config.rcon_port, &self.config.rcon_password, mc_command) {
                                                Ok(response) if response.is_empty() => "Minecraft command sent.".to_string(),
                                                Ok(response) => response,
                                                Err(error) => error,
                                            }
                                        }
                                        _ => format!("Unknown studio command: {}. Type help or prefix Minecraft commands with /.", command),
                                    };
                                    self.log(format!("> {}", command));
                                    self.log(response);
                                    self.console_input.clear();
                                }
                            }
                            if enter_pressed && !response.has_focus() {
                                ctx.request_repaint();
                            }
                        });
                    });
                });
            });
        });

        let mut confirm_profile_removal = false;
        let mut cancel_profile_removal = false;
        if let Some((name, folder)) = self.delete_confirmation.clone() {
            egui::Window::new("Remove server profile?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("Remove '{}' from the profile list?", name));
                    ui.label("This keeps the server folder, mods, and world files on disk.");
                    ui.label(format!("Folder: {}", App::server_folder_path(&folder).display()));
                    if self.running && self.server_selected == name {
                        ui.colored_label(p.danger, "Stop this server before removing its profile.");
                    }
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!(self.running && self.server_selected == name),
                            egui::Button::new("Remove profile only").fill(p.danger)).clicked() {
                            confirm_profile_removal = true;
                        }
                        if ui.button("Cancel").clicked() { cancel_profile_removal = true; }
                    });
                });
            if confirm_profile_removal {
                self.remove_server_profile(&name, &folder);
                self.delete_confirmation = None;
            } else if cancel_profile_removal {
                self.delete_confirmation = None;
            }
        }

        #[cfg(target_os = "windows")]
        if let Some(webview) = &self.modrinth_webview {
            let _ = webview.set_visible(self.tab == 4 && self.delete_confirmation.is_none());
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Minecraft Server Studio")
            .with_inner_size([1040.0, 780.0])
            .with_min_inner_size([920.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Minecraft Server Studio",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}
