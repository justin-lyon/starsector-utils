# Starsector Utils

A desktop app for planning your Starsector campaign, for Windows, macOS and Linux.

- **Planet Search**: choose one of your campaigns, describe the planets you want, and get the star systems that contain all of them.
- **Ship Search**: filter the game's ships and see their details. Every ship has its own page.
- **Favorite Ships**: star a ship in Ship Search or on its page, and browse just the ones you've starred.
- **Fitting Planner**: fit a ship with weapons, fighters and hullmods, and set its vents and capacitors. You can start from one of the game's own loadouts.
- **Fittings**: browse, search and share the fittings you've saved.
- **Fleets**: group saved fittings into fleets, each with a name and description, and set how many ships use each one.

Built with [Tauri](https://tauri.app), Rust, Vue 3 and Vuetify.

## Install

Download the latest version from [Releases](https://github.com/justin-lyon/starsector-utils/releases). The app isn't signed, so your system warns you the first time you open it.

- **Windows**: run the file ending in `x64-setup.exe`. If Windows says it protected your PC, choose **More info**, then **Run anyway**. It installs for your account only, so it doesn't need an administrator. If Smart App Control is on, Windows blocks the app.
- **Mac**: open the file ending in `aarch64.dmg` for an M-series chip or `x64.dmg` for Intel, and drag the app to Applications. If macOS says the app is damaged or can't be checked, run `xattr -cr "/Applications/Starsector Utils.app"` in Terminal, then open it again.
- **Linux**: make the `.AppImage` executable and run it, or install the `.deb` on Debian and Ubuntu.

When a newer version is released, the app offers it the next time it opens. Nothing is installed until you choose **Update**. On Linux, the `.deb` asks for your password to install it.

## You need your own copy of Starsector

This project contains none of the game's files, which are licensed. The first time the app opens, it asks for your Starsector folder and imports ships, weapons, hullmods and pictures from it. The game isn't changed. To import again, such as after a game update, use Settings.

Please don't add game files to this repository.

## Develop

You need [Node.js](https://nodejs.org) 22.12 or newer, [Rust](https://rustup.rs), and [Tauri's requirements](https://tauri.app/start/prerequisites/) for your system.

| Command | What it does |
| --- | --- |
| `npm install` | Installs the front end's libraries |
| `npm run tauri dev` | Runs the app and updates it as you edit |
| `npm run tauri build` | Builds an installer for the system you're on |
| `npm run tauri icon app-icon.svg` | Makes every icon again after you change `app-icon.svg` |
| `npm run check:files` | Checks that Git isn't tracking any game files |
| `npm test` | Tests the front end. Tests that need game data use what the app has imported on your computer, and are skipped if there's none |
| `cargo test` (in `src-tauri`) | Tests the Rust side, using a tiny made-up game |
| `cargo clippy` and `cargo fmt` (in `src-tauri`) | Checks and formats the Rust code |

Run this once after cloning, so Git refuses to commit game files:

```
git config core.hooksPath .githooks
```

GitHub runs the same check, and all the tests, on every push to `main`.

## Build on GitHub

Open **Actions**, choose **Build Windows**, **Build macOS** or **Build Linux**, then **Run workflow**. When it finishes, the installers are under **Artifacts** on that run's page.

## Update key

The app only installs updates signed with this project's key. Tauri requires it, and it's free. It's separate from the paid certificates that remove the warnings from Windows and macOS.

- The public key is `pubkey` in `src-tauri/tauri.conf.json`.
- The private key and its password are the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. **Keep a backup of both, and never commit them.** Without them, copies people already have can't be updated.

The app doesn't look for updates under `npm run tauri dev`. To see how an offer looks, set `VITE_PRETEND_UPDATE` to a version first, such as `$env:VITE_PRETEND_UPDATE = '9.9.9'` in PowerShell. It installs nothing.

## Release

1. Raise the version with `npm version patch --no-git-tag-version` (or `minor`), then commit and push. The one in `package.json` is the app's only version number. GitHub makes the tag when you publish.
2. On GitHub, open **Actions**, choose **Release**, then **Run workflow**. It runs the tests, then builds for Windows, macOS and Linux.
3. Open **Releases**, try the installers in the new draft, and publish it. Everyone's app then offers the new version.

## How it's organized

Rust handles files and storage. Vue handles everything on screen, including the fitting rules and searches, which work on data already in memory.

| Folder | What's in it |
| --- | --- |
| `src/api/backend.js` | Every call from Vue to Rust |
| `src/views`, `src/components`, `src/composables` | Pages, their parts, and shared state |
| `src/utils` | Searches, fitting rules and labels |
| `src/router/index.js` | Pages. Add one to `pages` and it appears on Home and in the navigation tray |
| `src-tauri/src/commands` | What Vue can ask for |
| `src-tauri/src/db.rs`, `src-tauri/migrations` | The SQLite database. Add a new migration for a change; never edit an old one |
| `src-tauri/src/game` | Reads Starsector's files and builds the app's data |
| `src-tauri/src/saves` | Finds campaigns and reads their star systems |
| `src-tauri/capabilities` | What the window is allowed to do |

If the shape of the imported data changes, raise `DATA_VERSION` in `src-tauri/src/game/mod.rs`. The app then imports again by itself.

## Where the app keeps its data

| | Database (settings, fittings, fleets and favorites) | Imported game data |
| --- | --- | --- |
| Windows | `%APPDATA%\io.jlyon.starsector-utils` | `%LOCALAPPDATA%\io.jlyon.starsector-utils\game-data` |
| macOS | `~/Library/Application Support/io.jlyon.starsector-utils` | the same folder, in `game-data` |
| Linux | `~/.local/share/io.jlyon.starsector-utils` | the same folder, in `game-data` |

## Good to know

- Ships and items the game hides from its codex are left out unless you turn them on. Items added by mods aren't included.
- Campaigns are read from the `saves` folder in your Starsector folder, and are never changed.
- **Exclude Colonized Systems** skips every system where someone lives, on a planet or a station. Abandoned stations and hidden pirate or Luddic Path bases don't count.
- Flux totals and weapon figures are before most hullmod effects and all skill bonuses.
- **Flux Build-Up** in the Fitting Planner averages each weapon over its whole firing cycle, so real flux arrives in bursts around that figure. It doesn't include damage to the shields.
- Which hullmods suit which ships is written in game code, so those rules are copied by hand in `src/utils/fitting.js`. Some may be missing.
- A few hullmod descriptions exist only in game code, so `src-tauri/src/game/hullmods.rs` has its own wording for those. Their numbers still come from the game.
- Each fitting records the Starsector version it was made for, and shows a warning if you now have a different one. Saving it again marks it as up to date.
- When the game is updated, the app notices the next time it opens and imports again.
- An exported fitting is a string that starts with `SSU1.`. The format is in `src/utils/fittingCode.js`.

## License

The code is under the [BSD 3-Clause License](LICENSE). Starsector and its files belong to Fractal Softworks. They aren't part of this project or covered by its license.
