# Self-host MC Server

A native Windows application for configuring and running Minecraft Java Edition servers. It includes a dark desktop UI, server profiles, RCON console commands, network and firewall controls, Minecraft Java software selection, and a Playit.gg setup guide.

> **AI-created disclaimer:** This project was created entirely by AI assistance. It is an independent community project and is not affiliated with, endorsed by, or maintained by Mojang Studios, Microsoft, Playit.gg, Paper, Fabric, Forge, or any other third party.

## Features

- Native Windows desktop interface built with Rust and egui
- Dark Midnight, Crimson, Violet, and Ocean themes
- Server profile list with New Server and Delete actions
- Vanilla, Paper, Fabric, Forge, and Spigot software choices
- Stable Minecraft release selection from 1.7.10 through 26.4 (snapshots excluded)
- EULA auto-acceptance for generated server files
- Server name, MOTD, bind IP, port, RAM, and player limits
- Offline mode, whitelist, and PvP settings
- RCON console with minimum 4-character password enforcement
- Minecraft commands such as `/give`, `/op`, `/gamemode`, `/time`, `/tp`, `/whitelist`, and `/list`
- Live server log/console area
- `mods/` and `config/` folders for modded servers
- Embedded Modrinth website browser with scrolling, address bar, Back/Forward, and Reload
- Optional Windows Firewall exposure toggle
- Playit.gg link/button for public tunnel setup

## Requirements

- Windows 10 or Windows 11
- Java 21 recommended for current Minecraft releases
- Internet connection for downloading server software and Java runtimes
- Git for Windows when building Spigot with official BuildTools
- Rust toolchain only for building from source
- Microsoft Edge WebView2 Runtime for the embedded Modrinth website (normally present on current Windows installs)
- Administrator approval only for the temporary Windows Firewall rule

## Install and Run

Build the release first so the matching x64 WebView2 loader is staged beside the app:

```powershell
.\build.ps1
```

Then run the elevated PowerShell installer:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

The installer copies both the app and `WebView2Loader.dll` into Program Files.

This installs the app to:

```text
C:\Program Files\MinecraftServerStudio
```

and adds:

```text
Minecraft Server Studio
```

under the Start Menu.

Uninstall with:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall
```

A prebuilt binary can also be downloaded from the Releases page if provided.

From source:

```powershell
rustup default stable-x86_64-pc-windows-gnu
cargo build --release
.\target\release\minecraftserverstudiorust.exe
```

## Java Setup

Install Eclipse Temurin 21:

```powershell
winget install --exact --id EclipseAdoptium.Temurin.21.JDK
```

Set `JAVA_HOME` permanently:

```powershell
[Environment]::SetEnvironmentVariable(
  'JAVA_HOME',
  'C:\Program Files\Eclipse Adoptium\jdk-21.0.13.10002-hotspot',
  'User'
)
```

Restart the app after changing Java settings. The app searches `JAVA_HOME`, `PATH`, the Eclipse Adoptium directory, and common Minecraft runtime locations.

## Creating a Server

1. Open the app.
2. Click **+ New Server**.
3. Set a server name and description/MOTD.
4. Choose Vanilla, Paper, Fabric, or Forge.
5. Select the Minecraft version.
6. Open **Network** and configure:
   - Bind IP: `0.0.0.0`
   - Server port: `25565`
   - RCON port: `25575`
   - RCON password: at least 4 characters
7. Accept the generated server setup and press **Start**.

When you click **+ New Server**, the app immediately creates a dedicated folder independent of the display name:

```text
%LOCALAPPDATA%\MinecraftServerStudio\servers\server-data-<number>\
```

Profiles and new server data use this stable per-user location whether the app is launched from the Start Menu or from a development build. Existing legacy server folders are kept where they are and their profile paths are migrated without moving or deleting files.

In **General**, edit **Server folder name (independent)** and click **Apply folder name** to rename the directory separately from the server display name. The app moves the existing folder and contents; it won’t overwrite an existing destination.

Removing a profile removes it from the list only. The confirmation dialog explains that its server folder, mods, and world files are kept on disk.

Generated files include:

```text
server.properties
eula.txt
mods/
config/
```

First start setup depends on the selected software:

- **Vanilla:** downloads the official server JAR from Mojang's version manifest.
- **Paper:** selects the newest stable build from PaperMC's API and downloads its server JAR.
- **Fabric:** selects a stable compatible Fabric Loader and Installer from Fabric's metadata, then downloads the server launcher.
- **Forge:** downloads the recommended Forge installer (or latest stable build when no recommendation exists), verifies the Mojang server JAR against its official SHA-1 before installation, runs `--installServer`, then launches using Forge's generated argument file.
- **Spigot:** downloads the official Spigot BuildTools JAR and builds the selected release locally. Git for Windows is required; the initial build can take several minutes. The resulting server JAR is cached for that version.

Incomplete downloads are discarded and retried instead of being treated as valid server JARs. Some very old/new version and software combinations may not be published by that project's maintainers; the app reports when no compatible release exists.

## Modrinth Website Browser

Open the **Modrinth Browser** tab to see the actual Modrinth website inside the app. It has a browser address bar, Back/Forward, Reload, and normal website scrolling; use Modrinth's own search, project pages, and controls.

The embedded view uses the Microsoft Edge WebView2 Runtime. Current Windows installations normally include it. If the browser fails to initialize, install the official runtime from <https://developer.microsoft.com/microsoft-edge/webview2/> and restart the app.

Modrinth downloads ending in `.jar` are routed to the selected server profile's `mods/` folder. Other file types are blocked from that folder. Restart the server after downloading to load the mod.

> **Server mods only:** The server `mods/` folder cannot use resource packs, shader packs, client-only mods, or `.mrpack` modpacks. Those are for a Minecraft client or require a separate pack-install workflow. A `.jar` extension alone does not guarantee server compatibility—check the project's loader, Minecraft version, and server-side support on Modrinth.

## Starting and Stopping

- **Start** launches the Java process.
- **Stop** stops the Java process.
- **Server stopped** means no server process is active.
- The live console is below the settings tabs.

The console supports:

```text
help
status
clear
start
stop
/give @a minecraft:diamond 64
/op PlayerName
/gamemode creative PlayerName
/time set day
/weather clear
/tp PlayerName 100 64 100
/whitelist add PlayerName
/list
```

Studio commands can also be entered without `/`. Known Minecraft commands are forwarded through RCON.

## Public Hosting With Playit.gg

Friends do not need Playit.gg. Only the host runs the Playit agent.

### Install Playit

1. Download Playit from <https://playit.gg/download/> or the official GitHub release.
2. Start `playit-gui.exe`.
3. Sign in or create a Playit account.
4. Link the agent to the account.
5. Confirm the Playit agent/service is running.

### Create a Tunnel

1. Open Playit and choose **Tunnels** or **Create Tunnel**.
2. Select **Minecraft Java** or a custom TCP tunnel.
3. Set:
   - Protocol: **TCP**
   - Local host: `127.0.0.1`
   - Local port: `25565`
   - Proxy Protocol: **OFF**
4. Enable the tunnel.
5. Copy the public address Playit assigns.

The address normally looks like:

```text
name.region.join.example:12345
```

Friends use that full address in Minecraft Java:

**Multiplayer → Direct Connection → Paste address**

Friends do not install Playit. They only need normal Java Minecraft and a Microsoft account when `online-mode=true`.

## Windows Firewall

Minecraft Java needs inbound TCP port `25565`.

The app can create a temporary Windows Firewall rule. Approval is requested with a Windows Administrator prompt.

Manual PowerShell rule:

```powershell
New-NetFirewallRule `
  -DisplayName "Minecraft Temporary 25565" `
  -Direction Inbound `
  -Protocol TCP `
  -LocalPort 25565 `
  -Action Allow
```

Remove it with:

```powershell
Remove-NetFirewallRule -DisplayName "Minecraft Temporary 25565"
```

## Security Guidelines

- Use `online-mode=true` for public servers.
- Enable a whitelist for private friends-only servers.
- Never expose RCON port `25575` publicly.
- Use a strong, unique RCON password.
- Use trusted plugins and mods only.
- Keep Java, Minecraft, plugins, and the app updated.
- Avoid offline/cracked mode because it permits username spoofing.
- Back up the `world/` and server folders regularly.
- Do not commit RCON passwords, worlds, player data, or Playit secrets.

## LAN Access

On another device on the same network, use the host PC's LAN IP:

```text
192.168.178.102:25565
```

To find the host IP:

```powershell
Get-NetIPAddress -AddressFamily IPv4 |
  Where-Object { $_.IPAddress -notmatch '^(127\\.|169\\.254\\.)' }
```

## Router Port Forwarding

Router forwarding is optional when using Playit or Tailscale.

If using router forwarding instead:

- External protocol: TCP
- External port: `25565`
- Internal IP: host PC LAN IP
- Internal port: `25565`

Do not forward RCON port `25575`.

CGNAT or carrier routing can prevent router forwarding. A tunnel is more reliable in that situation.

## Disclaimer and Liability

This project is **entirely AI-generated** and may contain bugs, incomplete features, or unsafe assumptions. Review all code and firewall rules before use. The author/user assumes all risks of opening ports, running servers, downloading software, sharing server addresses, and forwarding Minecraft commands.

Minecraft and related names are trademarks of their respective owners. Playit.gg is a third-party service subject to its own terms and privacy policy.
