# AppCord

Show the apps you choose in your Discord activity. Works on Windows, macOS and Linux.

Pick an app that is running, or choose its file. Whenever it runs, AppCord shows it on your Discord profile. For each app you can set:

- the name, the activity type and two lines of text
- the elapsed time
- a logo, found from the app's name, or any image with a public `https://` link
- up to two buttons with links

AppCord stays in the menu bar or notification area, can start with your computer, and tells you when an update is available.

## Install

Download the file for your system from the [releases page](https://github.com/drastikOFF/appcord/releases).

The builds are not signed with an Apple or Microsoft certificate, so your system may warn you the first time:

- **macOS:** try to open AppCord, then go to System Settings > Privacy & Security and choose Open Anyway.
- **Windows:** in the SmartScreen window, choose More info, then Run anyway.

The Discord desktop app must be running, with activity sharing turned on in its settings. Discord in a browser does not work.

## Good to know

- AppCord shows up to four apps at once. If more are running, the four opened last are shown. To show only one, turn on "Show one app at a time" in the settings.
- Discord displays a single "Playing" activity. If several of your apps use this type, the one opened first keeps it and the others appear as "Watching".
- You may not see your own buttons on your profile. Other people do.
- Programs run by an interpreter, such as Python scripts, appear as the interpreter.
- On Linux, some launchers are scripts that start another program. Pick the app from the running list rather than by file.
- Your settings stay on your computer. AppCord talks to the local Discord app, to GitHub to look for updates, and to the image links you use. To suggest a logo, it sends the app's name to the App Store and Flathub, and downloads Discord's public list of games when needed.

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

Discord displays one activity per application ID, so AppCord has four, in `src-tauri/src/config.rs`. They are public. To try others, set `APPCORD_DISCORD_CLIENT_IDS` to a comma-separated list when you start AppCord. AppCord never needs a client secret or a bot token, so do not add one to the code.

### Publish a version

1. Change the version in `package.json` and `src-tauri/Cargo.toml`.
2. Push a tag such as `v0.1.0`.
3. GitHub builds the installers and prepares a draft release. Check it, then publish it.

The build needs the `TAURI_SIGNING_PRIVATE_KEY` repository secret, which signs updates. Keep a copy of this key: without it, installed versions cannot be updated.

## Code layout

| File | Role |
| - | - |
| `src/main.ts`, `src/style.css` | Interface |
| `src/art.ts` | Dithered logos and drawings in characters |
| `src-tauri/src/processes.rs` | Finds running apps |
| `src-tauri/src/discord.rs` | Talks to Discord |
| `src-tauri/src/engine.rs` | Decides what to show |
| `src-tauri/src/logos.rs` | Finds logos |
| `src-tauri/src/config.rs` | Settings and their limits |

## License

[GPL-3.0](LICENSE). The fonts, Jacquard 24 and Cousine, are under their own open licenses, in `public/licenses`. AppCord is not affiliated with Discord.
