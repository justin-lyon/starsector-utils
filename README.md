# Starsector Utils

A desktop app for planning your Starsector campaign, for Windows, macOS and Linux. Search your campaigns for planets, browse ships, plan fittings, and group them into fleets.

You need your own copy of Starsector. The app asks for its folder the first time it opens and imports what it needs. It never changes the game or your saves.

## Install

Download the latest version from [Releases](https://github.com/justin-lyon/starsector-utils/releases). The app isn't signed, so your system warns you the first time.

- **Windows**: run the `x64-setup.exe`. If Windows says it protected your PC, choose **More info**, then **Run anyway**. Smart App Control, if it's on, blocks the app.
- **Mac**: open the `aarch64.dmg` for an M-series chip or the `x64.dmg` for Intel, and drag the app to Applications. If macOS says it's damaged or can't be checked, run `xattr -cr "/Applications/Starsector Utils.app"` in Terminal.
- **Linux**: make the `.AppImage` executable and run it, or install the `.deb`.

The app offers new versions when it opens.

## If something goes wrong

Send the log file. It can include folder names from your computer.

- **Windows**: `%LOCALAPPDATA%\io.jlyon.starsector-utils\logs`
- **macOS**: `~/Library/Logs/io.jlyon.starsector-utils`
- **Linux**: `~/.local/share/io.jlyon.starsector-utils/logs`

## Develop

You need [Node.js](https://nodejs.org) 22.12 or newer, [Rust](https://rustup.rs), and [Tauri's requirements](https://tauri.app/start/prerequisites/).

```
git config core.hooksPath .githooks
npm install
npm run tauri dev
```

The first line makes Git refuse to commit game files. They're licensed, so please don't add any. See [AGENTS.md](AGENTS.md) for how the project works and how to release it.

## License

The code is under the [BSD 3-Clause License](LICENSE). Starsector and its files belong to Fractal Softworks and aren't part of this project.
