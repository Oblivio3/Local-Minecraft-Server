# Self-host MC Server

A native Windows application for configuring and running Minecraft Java Edition servers. It includes a dark desktop UI, server profiles, RCON console commands, network and firewall controls, Minecraft Java software selection, and a Playit.gg setup guide.

> **AI-created disclaimer:** This project was created entirely by AI assistance. It is an independent community project and is not affiliated with, endorsed by, or maintained by Mojang Studios, Microsoft, Playit.gg, Paper, Fabric, Forge, or any other third party.

## Features

- Native Windows desktop interface built with Rust and egui
- Dark Midnight, Crimson, Violet, and Ocean themes
- Server profile list with New Server and Delete actions
- Vanilla, Paper, Fabric, and Forge software choices
- Minecraft version selection
- EULA auto-acceptance for generated server files
- Server name, MOTD, bind IP, port, RAM, and player limits
- Offline mode, whitelist, and PvP settings
- RCON console with minimum 4-character password enforcement
- Minecraft commands such as `/give`, `/op`, `/gamemode`, `/time`, `/tp`, `/whitelist`, and `/list`
- Live server log/console area
- `mods/` and `config/` folders for modded servers
- Optional Windows Firewall exposure toggle
- Playit.gg link/button for public tunnel setup

## Requirements

- Windows 10 or Windows 11
- Java 21 recommended for current Minecraft releases
- Internet connection for downloading server software and Java runtimes
- Rust toolchain only for building from source
- Administrator approval only for the temporary Windows Firewall rule

## Install and Run

An elevated PowerShell installer is included for Windows:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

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

When you click **+ New Server**, the app immediately creates a dedicated server folder under:

```text
servers/<server-name>/
```

Generated files include:

```text
server.properties
eula.txt
mods/
config/
```

The server JAR is downloaded only when the app cannot find it in the server folder.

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
