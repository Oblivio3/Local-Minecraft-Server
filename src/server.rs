use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use sha1::{Digest, Sha1};

const SERVERDATA_AUTH: i32 = 3;
const SERVERDATA_EXECCOMMAND: i32 = 2;

#[derive(Clone, Debug)]
pub enum ServerLaunch {
    Jar(String),
    ForgeArgs(String),
}

pub struct ServerProcess {
    child: Option<Child>,
}

impl Default for ServerProcess {
    fn default() -> Self { Self { child: None } }
}

impl ServerProcess {
    pub fn running(&mut self) -> bool {
        if let Some(child) = &mut self.child {
            matches!(child.try_wait(), Ok(None))
        } else { false }
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub fn start(
        &mut self,
        folder: &Path,
        java_path: &Path,
        launch: &ServerLaunch,
        ram_gb: u16,
        log_tx: std::sync::mpsc::Sender<String>,
    ) -> Result<(), String> {
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        if !java_path.exists() {
            return Err(format!("Java executable not found: {}", java_path.display()));
        }

        let mut command = Command::new(java_path);
        command.current_dir(folder);
        match launch {
            ServerLaunch::Jar(jar_name) => {
                let jar = folder.join(jar_name);
                if !jar.exists() {
                    return Err(format!("Server JAR not found: {}", jar.display()));
                }
                command.args(["-Xms1G", &format!("-Xmx{}G", ram_gb), "-jar", jar_name, "nogui"]);
            }
            ServerLaunch::ForgeArgs(args_file) => {
                fs::write(folder.join("user_jvm_args.txt"), format!("-Xms1G\n-Xmx{}G\n", ram_gb))
                    .map_err(|e| format!("Could not write Forge JVM settings: {}", e))?;
                command.args(["@user_jvm_args.txt", &format!("@{}", args_file), "nogui"]);
            }
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;

        if let Some(stdout) = child.stdout.take() {
            let tx = log_tx.clone();
            thread::spawn(move || read_output(stdout, tx));
        }
        if let Some(stderr) = child.stderr.take() {
            let tx = log_tx;
            thread::spawn(move || read_output(stderr, tx));
        }

        self.child = Some(child);
        Ok(())
    }
}

fn read_output<R: Read + Send + 'static>(mut stream: R, tx: std::sync::mpsc::Sender<String>) {
    let mut buffer = [0u8; 4096];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                let text = String::from_utf8_lossy(&buffer[..n]);
                for line in text.lines() { let _ = tx.send(line.to_string()); }
            }
            Err(_) => break,
        }
    }
}

pub fn ensure_jar(folder: &Path, software: &str, version: &str, java_path: &Path) -> Result<ServerLaunch, String> {
    fs::create_dir_all(folder).map_err(|e| format!("Could not create server folder: {}", e))?;
    match software {
        "Vanilla" => Ok(ServerLaunch::Jar(ensure_vanilla_jar(folder, version)?)),
        "Paper" => Ok(ServerLaunch::Jar(ensure_paper_jar(folder, version)?)),
        "Fabric" => Ok(ServerLaunch::Jar(ensure_fabric_jar(folder, version)?)),
        "Forge" => ensure_forge_server(folder, version, java_path),
        "Spigot" => Ok(ServerLaunch::Jar(ensure_spigot_jar(folder, version, java_path)?)),
        other => Err(format!("Unsupported server software: {}", other)),
    }
}

fn http_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent("MinecraftServerStudio/0.1.0")
        .timeout(std::time::Duration::from_secs(300))
        .build().map_err(|e| e.to_string())
}

fn ensure_fabric_jar(folder: &Path, version: &str) -> Result<String, String> {
    let jar_name = "fabric-server-launch.jar";
    let jar = folder.join(jar_name);
    if is_valid_jar(&jar) { return Ok(jar_name.into()); }
    let client = http_client()?;
    let loaders: Vec<serde_json::Value> = client
        .get(format!("https://meta.fabricmc.net/v2/versions/loader/{}", version))
        .send().map_err(|e| format!("Could not query Fabric loaders: {}", e))?
        .error_for_status().map_err(|e| format!("Fabric API returned an error: {}", e))?
        .json().map_err(|e| format!("Could not parse Fabric loader list: {}", e))?;
    let loader = loaders.iter()
        .find(|item| item["loader"]["stable"].as_bool() == Some(true))
        .or_else(|| loaders.first())
        .and_then(|item| item["loader"]["version"].as_str())
        .ok_or_else(|| format!("Fabric has no loader for Minecraft {}", version))?;

    let installers: Vec<serde_json::Value> = client
        .get("https://meta.fabricmc.net/v2/versions/installer")
        .send().map_err(|e| format!("Could not query Fabric installers: {}", e))?
        .error_for_status().map_err(|e| format!("Fabric installer API returned an error: {}", e))?
        .json().map_err(|e| format!("Could not parse Fabric installer list: {}", e))?;
    let installer = installers.iter()
        .find(|item| item["stable"].as_bool() == Some(true))
        .or_else(|| installers.first())
        .and_then(|item| item["version"].as_str())
        .ok_or_else(|| "Fabric has no available server installer".to_string())?;
    let url = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{}/{}/{}/server/jar",
        version, loader, installer
    );
    download_file(&url, &jar).map_err(|e| format!("Fabric {} download failed: {}", version, e))?;
    Ok(jar_name.into())
}

fn forge_build_version(minecraft_version: &str) -> Result<String, String> {
    let client = http_client()?;
    let promotions: serde_json::Value = client
        .get("https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json")
        .send().map_err(|e| format!("Could not query Forge promotions: {}", e))?
        .error_for_status().map_err(|e| format!("Forge promotions returned an error: {}", e))?
        .json().map_err(|e| format!("Could not parse Forge promotions: {}", e))?;
    for suffix in ["recommended", "latest"] {
        let key = format!("{}-{}", minecraft_version, suffix);
        if let Some(build) = promotions["promos"][&key].as_str() {
            return Ok(build.to_string());
        }
    }

    let metadata = client
        .get("https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml")
        .send().map_err(|e| format!("Could not query Forge Maven metadata: {}", e))?
        .error_for_status().map_err(|e| format!("Forge Maven returned an error: {}", e))?
        .text().map_err(|e| e.to_string())?;
    let prefix = format!("{}-", minecraft_version);
    let mut builds: Vec<String> = metadata.split("<version>")
        .filter_map(|part| part.split("</version>").next())
        .filter_map(|full| full.strip_prefix(&prefix))
        .filter(|build| !build.is_empty() && build.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .map(str::to_string)
        .collect();
    builds.sort_by(|a, b| compare_numeric_versions(a, b));
    builds.pop().ok_or_else(|| format!("Forge has no stable build for Minecraft {}", minecraft_version))
}

fn compare_numeric_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let left: Vec<u64> = a.split('.').map(|part| part.parse().unwrap_or(0)).collect();
    let right: Vec<u64> = b.split('.').map(|part| part.parse().unwrap_or(0)).collect();
    for index in 0..left.len().max(right.len()) {
        match left.get(index).copied().unwrap_or(0).cmp(&right.get(index).copied().unwrap_or(0)) {
            std::cmp::Ordering::Equal => continue,
            order => return order,
        }
    }
    std::cmp::Ordering::Equal
}

fn existing_forge_args(folder: &Path, minecraft_version: &str) -> Option<String> {
    let marker = folder.join(".studio-forge-build");
    if let Ok(build) = fs::read_to_string(&marker) {
        let build = build.trim();
        let relative = format!("libraries/net/minecraftforge/forge/{}-{}/win_args.txt", minecraft_version, build);
        if folder.join(&relative).exists() { return Some(relative); }
    }

    let forge_root = folder.join("libraries/net/minecraftforge/forge");
    let mut candidates: Vec<(String, String)> = fs::read_dir(forge_root).ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let build = name.strip_prefix(&format!("{}-", minecraft_version))?.to_string();
            let relative = format!("libraries/net/minecraftforge/forge/{}/win_args.txt", name);
            folder.join(&relative).exists().then_some((build, relative))
        })
        .collect();
    candidates.sort_by(|a, b| compare_numeric_versions(&a.0, &b.0));
    candidates.pop().map(|(build, path)| {
        let _ = fs::write(marker, build);
        path
    })
}

fn ensure_forge_vanilla_server_jar(folder: &Path, minecraft_version: &str) -> Result<String, String> {
    let (url, expected_sha1) = vanilla_server_artifact(minecraft_version)?;
    let destination = folder.join("libraries/net/minecraft/server")
        .join(minecraft_version)
        .join(format!("server-{}.jar", minecraft_version));
    if is_valid_jar(&destination) && file_sha1(&destination).ok().as_deref() == Some(expected_sha1.as_str()) {
        return Ok(expected_sha1);
    }
    download_file_verified(&url, &destination, &expected_sha1)
        .map_err(|e| format!("Could not prepare the Mojang {} server JAR for Forge: {}", minecraft_version, e))?;
    Ok(expected_sha1)
}

fn write_forge_start_file(folder: &Path, args_file: &str) -> Result<(), String> {
    let jvm_args = folder.join("user_jvm_args.txt");
    if !jvm_args.exists() {
        fs::write(&jvm_args, "-Xms1G\n-Xmx4G\n").map_err(|e| e.to_string())?;
    }
    let start = format!("@echo off\njava @user_jvm_args.txt @{} nogui\npause\n", args_file);
    fs::write(folder.join("start.bat"), start).map_err(|e| e.to_string())
}

fn ensure_forge_server(folder: &Path, minecraft_version: &str, java_path: &Path) -> Result<ServerLaunch, String> {
    let existing_args = existing_forge_args(folder, minecraft_version);
    let vanilla_jar = folder.join("libraries/net/minecraft/server")
        .join(minecraft_version)
        .join(format!("server-{}.jar", minecraft_version));
    let vanilla_marker = folder.join(format!(".studio-mojang-server-{}.sha1", minecraft_version));
    if let (Some(args_file), Ok(expected_sha1)) = (existing_args.as_ref(), fs::read_to_string(&vanilla_marker)) {
        if is_valid_jar(&vanilla_jar)
            && file_sha1(&vanilla_jar).ok().as_deref() == Some(expected_sha1.trim())
        {
            write_forge_start_file(folder, args_file)?;
            return Ok(ServerLaunch::ForgeArgs(args_file.clone()));
        }
    }
    let vanilla_sha1 = ensure_forge_vanilla_server_jar(folder, minecraft_version)?;
    let build = forge_build_version(minecraft_version)?;
    let installer_name = format!("forge-installer-{}-{}.jar", minecraft_version, build);
    let installer_path = folder.join(&installer_name);
    if !is_valid_jar(&installer_path) {
        let url = format!(
            "https://maven.minecraftforge.net/net/minecraftforge/forge/{0}-{1}/forge-{0}-{1}-installer.jar",
            minecraft_version, build
        );
        download_file(&url, &installer_path)
            .map_err(|e| format!("Forge {} installer download failed: {}", minecraft_version, e))?;
    }

    let output = Command::new(java_path)
        .current_dir(folder)
        .args(["-jar", &installer_name, "--installServer"])
        .output()
        .map_err(|e| format!("Could not run Forge installer: {}", e))?;
    if !output.status.success() {
        return Err(format!("Forge installer failed ({}): {}", output.status, output_tail(&output)));
    }

    let args_file = format!("libraries/net/minecraftforge/forge/{}-{}/win_args.txt", minecraft_version, build);
    if folder.join(&args_file).exists() {
        fs::write(folder.join(".studio-forge-build"), &build).map_err(|e| e.to_string())?;
        fs::write(folder.join(format!(".studio-mojang-server-{}.sha1", minecraft_version)), &vanilla_sha1)
            .map_err(|e| e.to_string())?;
        write_forge_start_file(folder, &args_file)?;
        return Ok(ServerLaunch::ForgeArgs(args_file));
    }
    let universal = folder.join(format!("forge-{}-{}-universal.jar", minecraft_version, build));
    if is_valid_jar(&universal) {
        return Ok(ServerLaunch::Jar(universal.file_name().unwrap().to_string_lossy().into_owned()));
    }
    Err(format!("Forge installer completed but did not create its server launch files. {}", output_tail(&output)))
}

fn ensure_spigot_jar(folder: &Path, version: &str, java_path: &Path) -> Result<String, String> {
    let jar_name = "spigot.jar";
    let destination = folder.join(jar_name);
    if is_valid_jar(&destination) { return Ok(jar_name.into()); }
    if Command::new("git").arg("--version").output().is_err() {
        return Err("Spigot BuildTools requires Git for Windows. Install Git, restart this app, then try again.".into());
    }
    let build_dir = studio_data_root().join("BuildTools").join("Spigot").join(version);
    fs::create_dir_all(&build_dir).map_err(|e| format!("Could not create Spigot build folder: {}", e))?;
    let build_tools = build_dir.join("BuildTools.jar");
    if !is_valid_jar(&build_tools) {
        download_file(
            "https://hub.spigotmc.org/jenkins/job/BuildTools/lastSuccessfulBuild/artifact/target/BuildTools.jar",
            &build_tools,
        ).map_err(|e| format!("Could not download official Spigot BuildTools: {}", e))?;
    }

    let built_jar = build_dir.join(format!("spigot-{}.jar", version));
    if !is_valid_jar(&built_jar) {
        let output = Command::new(java_path)
            .current_dir(&build_dir)
            .args(["-Xms1G", "-Xmx4G", "-jar", "BuildTools.jar", "--rev", version])
            .output()
            .map_err(|e| format!("Could not run Spigot BuildTools: {}", e))?;
        if !output.status.success() {
            return Err(format!("Spigot BuildTools failed ({}): {}", output.status, output_tail(&output)));
        }
        if !is_valid_jar(&built_jar) {
            return Err(format!("BuildTools completed but did not produce spigot-{}.jar. {}", version, output_tail(&output)));
        }
    }
    copy_file_atomic(&built_jar, &destination)
        .map_err(|e| format!("Could not install the Spigot server JAR: {}", e))?;
    Ok(jar_name.into())
}

fn studio_data_root() -> PathBuf {
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local_app_data).join("MinecraftServerStudio");
    }
    if let Some(roaming_app_data) = std::env::var_os("APPDATA") {
        return PathBuf::from(roaming_app_data).join("MinecraftServerStudio");
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn output_tail(output: &std::process::Output) -> String {
    let text = format!("{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let mut lines: Vec<&str> = text.lines().rev().take(12).collect();
    lines.reverse();
    lines.join(" | ")
}

fn vanilla_server_artifact(version: &str) -> Result<(String, String), String> {
    let client = http_client()?;
    let manifest: serde_json::Value = client
        .get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
        .send().map_err(|e| format!("Could not fetch Minecraft version manifest: {}", e))?
        .error_for_status().map_err(|e| format!("Minecraft manifest returned HTTP error: {}", e))?
        .json().map_err(|e| format!("Could not parse Minecraft version manifest: {}", e))?;
    let entry = manifest["versions"].as_array()
        .and_then(|versions| versions.iter().find(|v| v["id"].as_str() == Some(version)))
        .ok_or_else(|| format!("Minecraft release {} was not found in Mojang's manifest", version))?;
    let version_url = entry["url"].as_str()
        .ok_or_else(|| "Minecraft version manifest entry has no metadata URL".to_string())?;
    let version_meta: serde_json::Value = client.get(version_url).send()
        .map_err(|e| format!("Could not fetch Minecraft {} metadata: {}", version, e))?
        .error_for_status().map_err(|e| format!("Minecraft metadata returned HTTP error: {}", e))?
        .json().map_err(|e| format!("Could not parse Minecraft {} metadata: {}", version, e))?;
    let url = version_meta["downloads"]["server"]["url"]
        .as_str().ok_or_else(|| format!("Mojang has no server JAR for release {}", version))?;
    let sha1 = version_meta["downloads"]["server"]["sha1"]
        .as_str().ok_or_else(|| format!("Mojang has no SHA-1 for the {} server JAR", version))?;
    Ok((url.to_string(), sha1.to_string()))
}

fn file_sha1(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 { break; }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn download_file_verified(url: &str, destination: &Path, expected_sha1: &str) -> Result<(), String> {
    download_file(url, destination)?;
    let actual = file_sha1(destination)?;
    if !actual.eq_ignore_ascii_case(expected_sha1) {
        let _ = fs::remove_file(destination);
        return Err(format!("SHA-1 mismatch; expected {}, got {}", expected_sha1, actual));
    }
    Ok(())
}

fn ensure_vanilla_jar(folder: &Path, version: &str) -> Result<String, String> {
    let jar_name = "server.jar";
    let destination = folder.join(jar_name);
    let (url, expected_sha1) = vanilla_server_artifact(version)?;
    if is_valid_jar(&destination) && file_sha1(&destination).ok().as_deref() == Some(expected_sha1.as_str()) {
        return Ok(jar_name.into());
    }
    download_file_verified(&url, &destination, &expected_sha1)
        .map_err(|e| format!("Vanilla {} download failed: {}", version, e))?;
    Ok(jar_name.into())
}

fn ensure_paper_jar(folder: &Path, version: &str) -> Result<String, String> {
    let jar_name = "paper.jar";
    let destination = folder.join(jar_name);
    if is_valid_jar(&destination) { return Ok(jar_name.into()); }
    let client = http_client()?;
    let index_url = format!("https://fill.papermc.io/v3/projects/paper/versions/{}/builds", version);
    let builds: Vec<serde_json::Value> = client.get(&index_url).send()
        .map_err(|e| format!("Could not query Paper builds for {}: {}", version, e))?
        .error_for_status().map_err(|e| format!("Paper API returned an error for {}: {}", version, e))?
        .json().map_err(|e| format!("Could not parse Paper build list: {}", e))?;

    let build = builds.iter()
        .filter(|build| build["channel"].as_str() == Some("STABLE"))
        .filter(|build| build["downloads"]["server:default"]["url"].as_str().is_some())
        .max_by_key(|build| build["id"].as_u64().unwrap_or(0))
        .ok_or_else(|| format!("No stable Paper build is available for {}", version))?;
    let url = build["downloads"]["server:default"]["url"]
        .as_str().ok_or_else(|| "Paper build has no server JAR URL".to_string())?;
    download_file(url, &destination).map_err(|e| format!("Paper {} download failed: {}", version, e))?;
    Ok(jar_name.into())
}

fn is_valid_jar(path: &Path) -> bool {
    if fs::metadata(path).map(|metadata| metadata.len() > 4).unwrap_or(false) {
        let mut file = match fs::File::open(path) { Ok(file) => file, Err(_) => return false };
        let mut signature = [0u8; 2];
        return file.read_exact(&mut signature).is_ok() && signature == *b"PK";
    }
    false
}

fn temporary_path(destination: &Path) -> Result<PathBuf, String> {
    let name = destination.file_name().and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid destination path: {}", destination.display()))?;
    Ok(destination.with_file_name(format!("{}.part", name)))
}

fn replace_file(temp: &Path, destination: &Path) -> Result<(), String> {
    if destination.exists() {
        fs::remove_file(destination).map_err(|e| format!("Could not replace {}: {}", destination.display(), e))?;
    }
    fs::rename(temp, destination).map_err(|e| e.to_string())
}

fn download_file(url: &str, destination: &Path) -> Result<(), String> {
    let parent = destination.parent().ok_or_else(|| "Download destination has no parent folder".to_string())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temp = temporary_path(destination)?;
    let result = (|| {
        let client = http_client()?;
        let mut response = client.get(url).send().map_err(|e| e.to_string())?
            .error_for_status().map_err(|e| e.to_string())?;
        let expected = response.content_length();
        let mut file = fs::File::create(&temp).map_err(|e| e.to_string())?;
        let copied = std::io::copy(&mut response, &mut file).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        if copied == 0 || expected.is_some_and(|expected| expected != copied) {
            return Err(format!("Download was incomplete (received {} bytes)", copied));
        }
        replace_file(&temp, destination)
    })();
    if result.is_err() { let _ = fs::remove_file(&temp); }
    result
}

fn copy_file_atomic(source: &Path, destination: &Path) -> Result<(), String> {
    let parent = destination.parent().ok_or_else(|| "Copy destination has no parent folder".to_string())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temp = temporary_path(destination)?;
    let result = (|| {
        fs::copy(source, &temp).map_err(|e| e.to_string())?;
        replace_file(&temp, destination)
    })();
    if result.is_err() { let _ = fs::remove_file(&temp); }
    result
}

pub fn ensure_server_layout(folder: &Path, motd: &str, bind_ip: &str, port: u16,
                            rcon_port: u16, rcon_password: &str, max_players: u16,
                            offline: bool, whitelist: bool, pvp: bool,
                            software: &str) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    fs::create_dir_all(folder.join("mods")).map_err(|e| e.to_string())?;
    fs::create_dir_all(folder.join("config")).map_err(|e| e.to_string())?;
    if software == "Spigot" {
        fs::create_dir_all(folder.join("plugins")).map_err(|e| e.to_string())?;
    }

    fs::write(folder.join("eula.txt"), "eula=true\n").map_err(|e| e.to_string())?;

    let properties = format!(
        "server-port={}\nserver-ip={}\nmotd={}\nmax-players={}\nonline-mode={}\nenforce-secure-profile=false\nwhite-list={}\npvp={}\nenable-rcon=true\nrcon.port={}\nrcon.password={}\nbroadcast-rcon-to-ops=true\n",
        port, bind_ip, motd, max_players,
        if offline { "false" } else { "true" },
        if whitelist { "true" } else { "false" },
        if pvp { "true" } else { "false" },
        rcon_port, rcon_password
    );
    fs::write(folder.join("server.properties"), properties).map_err(|e| e.to_string())?;

    if software == "Fabric" {
        let start = "@echo off\njava -Xms1G -Xmx4G -jar fabric-server-launch.jar nogui\npause\n";
        fs::write(folder.join("start.bat"), start).map_err(|e| e.to_string())?;
    }

    Ok(())
}

pub fn rcon(host: &str, port: u16, password: &str, command: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect((host, port)).map_err(|e| {
        format!("RCON connection failed (is the server running and enable-rcon=true?): {}", e)
    })?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).ok();

    rcon_packet(&mut stream, 1, SERVERDATA_AUTH, password)?;
    let auth = rcon_read_packet(&mut stream)?;
    if auth.id == -1 { return Err("RCON authentication failed: check the password".into()); }

    rcon_packet(&mut stream, 2, SERVERDATA_EXECCOMMAND, command)?;
    let response = rcon_read_packet(&mut stream)?;
    Ok(response.body.trim().to_string())
}

fn rcon_packet(stream: &mut TcpStream, id: i32, kind: i32, body: &str) -> Result<(), String> {
    let mut packet = Vec::new();
    let body_len = body.as_bytes().len() as i32;
    let size = 10 + body_len;
    packet.extend_from_slice(&size.to_le_bytes());
    packet.extend_from_slice(&id.to_le_bytes());
    packet.extend_from_slice(&kind.to_le_bytes());
    packet.extend_from_slice(body.as_bytes());
    packet.extend_from_slice(&[0u8, 0u8]);
    stream.write_all(&packet).map_err(|e| e.to_string())
}

fn rcon_read_packet(stream: &mut TcpStream) -> Result<RconPacket, String> {
    let mut header = [0u8; 12];
    stream.read_exact(&mut header).map_err(|e| e.to_string())?;
    let size = i32::from_le_bytes(header[0..4].try_into().unwrap());
    let id = i32::from_le_bytes(header[4..8].try_into().unwrap());
    let _kind = i32::from_le_bytes(header[8..12].try_into().unwrap());
    let body_len = (size - 10).max(0) as usize;
    let mut body = vec![0u8; body_len];
    stream.read_exact(&mut body).map_err(|e| e.to_string())?;
    let mut extra = [0u8; 2];
    let _ = stream.read_exact(&mut extra);
    Ok(RconPacket { id, body: String::from_utf8_lossy(&body).to_string() })
}

struct RconPacket {
    id: i32,
    body: String,
}

pub fn find_java() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(path) = std::env::var("JAVA_HOME") {
        candidates.push(PathBuf::from(path).join("bin/java.exe"));
    }

    if let Ok(path) = which_java_on_path() { candidates.push(path); }

    if let Ok(entries) = fs::read_dir(r"C:\Program Files\Eclipse Adoptium") {
        for entry in entries.flatten() {
            candidates.push(entry.path().join("bin/java.exe"));
        }
    }

    candidates.push(dirs_fallback_java());

    candidates.into_iter().find(|path| path.exists())
}

fn which_java_on_path() -> Result<PathBuf, String> {
    std::process::Command::new("where.exe")
        .arg("java")
        .output()
        .ok()
        .and_then(|out| {
            let text = String::from_utf8_lossy(&out.stdout);
            text.lines().next().map(PathBuf::from)
        })
        .ok_or_else(|| "java not found on PATH".to_string())
}

fn dirs_fallback_java() -> PathBuf {
    let user = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Public".into());
    PathBuf::from(user).join(".minecraft/runtime/java-runtime-gamma/bin/java.exe")
}
