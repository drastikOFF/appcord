```text
                                %%%%%%%%%%%%         888888888888:
               XXXXXX::         %%%%%%%%%%%%%.       88888888888888:
              XXXXXXXX::        %%%%%%%%%%%%%%::     88888...888888:
             XXXXXXXXXX:        %%%%%:...%%%%%::     88888:: 888888:
             XXXXXXXXXXX:       %%%%%%%%%%%%%%::     88888888888888:
            XXXXXX:XXXXX:       %%%%%%%%%%%%%:::     888888888888.:.
           :XXXXXXXXXXXXX:      %%%%%%%%%%%%.:       8888888......
           XXXXXXXXXXXXXXX:     %%%%%:.:.....        88888:..
           XXXXXXXXXXXXXXXX     %%%%%::              88888::
          XXXXX.:....XXXXXX:    %%%%%::              88888::
          XXXXX:     XXXXXX:    %%%%:.:               ....:
          .....:        ...888             ###########         XXXXXXXXXXXX
    %%%%%%%%%          88888888888.       :##############      XXXXXXXXXXXXX:
  %%%%%%%%%%%%:       88888888888888:     :##############:     XXXXX:.XXXXXXX:
 %%%%%%%%%%%%%%:     888888..8888888::    :#####:..:#####:     XXXXX:: XXXXXX::
%%%%%%:...%%%%%::    88888.::  88888::    :##############:     XXXXX::  XXXXX::
%%%%%::    ...:      88888::   88888::    :#############:.     XXXXX::  XXXXX::
%%%%%::              88888::   88888::    :############:.      XXXXX:: XXXXXX::
%%%%%%:   %%%%%:     888888:  888888::    :#####:.######:      XXXXXXXXXXXXX:.:
%%%%%%%.%%%%%%%::    888888888888888::    :#####: :######:     XXXXXXXXXXXX:.:
 %%%%%%%%%%%%%%::     .888888888888::     :#####:  :#####::    XXXXXXXXXX:..
   %%%%%%%%%%.::       .:888888.:..:      :####.:    .....:     ......:
     ..%%.:...             .....
```

# AppCord: custom Discord Rich Presence for any app

**Show the apps you choose in your Discord activity, up to four at once.** Free and open source, for Windows, macOS and Linux. No Discord developer account needed.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/demo-light.gif">
  <img src="docs/demo-dark.gif" alt="Adding Blender to AppCord: its logo turns into black and white dots, which start to drift away once the app is shown on Discord">
</picture>

## What it does

```text
 Blender ............... shown      name, type and two lines of text
 DaVinci Resolve ....... shown      a logo, found from the app's name
 Visual Studio Code .... shown      the elapsed time
 League of Legends ..... closed     up to two buttons with links
```

Pick an app that is running, or choose its file. Whenever it runs, AppCord shows it on your Discord profile, up to four apps at once. It stays in the menu bar or notification area, can start with your computer, and tells you when an update is available.

In the window, the dots of a logo drift away only while the app is on your profile. If they stand still, nobody sees it.

| `[ + Add an app ]` | `[ Settings ]` |
| - | - |
| ![The list of running apps, with a search field](docs/add.png) | ![The settings, between two columns drawn in characters](docs/settings.png) |

## Install

Download the file for your system from the [releases page](https://github.com/drastikOFF/appcord/releases). It is the only official source.

| System | File | Tested |
| - | - | - |
| macOS | `.dmg` | Yes |
| Windows | `-setup.exe` | Yes |
| Linux | `.deb`, `.rpm` or `.AppImage` | |

Your system will probably warn you the first time. Apple and Microsoft charge developers to be recognized, and AppCord is a free project that does not pay for it. The warning means that they do not know who made the app, not that they found something wrong with it. The code is all here if you want to check it or build it yourself.

### macOS

1. Open the `.dmg` file and drag AppCord into the Applications folder.
2. Open AppCord. macOS blocks it and shows this message. Click **Done**.

```text
 ________________________________________________________
|                                                        |
| "AppCord" Not Opened                                   |
|                                                        |
| Apple could not verify "AppCord" is free of malware    |
| that may harm your Mac or compromise your privacy.     |
|                                                        |
| [ Move to Trash ]   not this one                       |
| [ Done ]            <-- click here                     |
|________________________________________________________|
```

3. Open **System Settings > Privacy & Security** and scroll down to **Security**.
4. Next to the line about AppCord, click **Open Anyway**.
5. Confirm with your password or Touch ID.

If the line about AppCord is not there, open AppCord once more, then go back to the settings.

### Windows

1. Open the file that ends with `-setup.exe`.
2. If a blue window says that Windows protected your PC, click **More info**, then **Run anyway**.
3. Follow the installer.

### Linux

- **Debian, Ubuntu:** `sudo apt install ./AppCord_*_amd64.deb`
- **Fedora:** `sudo dnf install ./AppCord-*.x86_64.rpm`
- **Others:** make the AppImage executable with `chmod +x AppCord_*.AppImage`, then open it.

### Discord

The Discord desktop app must be running, with activity sharing turned on in its settings.

### If you use Discord in a browser

AppCord cannot reach Discord in a browser: only the desktop app accepts activities from other programs. Keep the desktop app open in the background, signed in to the same account, and go on using Discord in your browser.

There is no browser extension, on purpose. It would have to modify Discord's page, which [Discord's terms](https://discord.com/terms) forbid, and your account could be suspended.

## Good to know

- If more than four apps are running, the four opened last are shown. To show only one, turn on "Show one app at a time" in the settings.
- If several accounts are connected in Discord, your apps appear on all of them. Someone who sees two of your profiles could guess that they belong to the same person. Pause AppCord, or disconnect an account from Discord, if you do not want that.
- Discord displays a single "Playing" activity. If several of your apps use this type, the one opened first keeps it and the others appear as "Watching".
- You may not see your own buttons on your profile. Other people do.
- Programs run by an interpreter, such as Python scripts, appear as the interpreter.
- On Linux, some launchers are scripts that start another program. Pick the app from the running list rather than by file.
- Your settings stay on your computer. AppCord talks to the local Discord app, to GitHub to look for updates when it starts and once a day, and to the image links you use. To suggest a logo, it sends the app's name to the App Store and Flathub, and downloads Discord's public list of games when needed.

## Build from source

You need [Node.js](https://nodejs.org) 22 or later, [Rust](https://rustup.rs), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
npm install
npm run tauri dev
```

To make an installer:

```bash
npm run tauri build
```

To run the tests:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

### Discord application IDs

Discord displays one activity per application ID, so AppCord has four, in `src-tauri/src/config/client_ids.rs`. They are public. To try others, set `APPCORD_DISCORD_CLIENT_IDS` to a comma-separated list when you start AppCord. AppCord never needs a client secret or a bot token, so do not add one to the code.

### Publish a version

1. Change the version in `package.json` and `src-tauri/Cargo.toml`.
2. Push a tag such as `v0.1.0`.
3. GitHub builds the installers and prepares a draft release. Check it, then publish it.

The build needs the `TAURI_SIGNING_PRIVATE_KEY` repository secret, which signs updates. Keep a copy of this key: without it, installed versions cannot be updated.

## Code layout

| Folder | Role |
| - | - |
| `src/` | Interface |
| `src/entry/` | Page of an app: form, logo search and preview |
| `src/art/` | Dithered logos and drawings in characters |
| `src-tauri/src/processes/` | Finds running apps |
| `src-tauri/src/discord/` | Talks to Discord |
| `src-tauri/src/engine/` | Decides what to show |
| `src-tauri/src/logos/` | Finds logos |
| `src-tauri/src/config/` | Settings and their limits |
| `src-tauri/src/updates/` | Looks for updates |
| `src-tauri/src/window/` | Opens and closes the window |

## License

[GPL-3.0](LICENSE). The fonts, Jacquard 24 and Cousine, are under their own open licenses, in `public/licenses`. AppCord is not affiliated with Discord.
