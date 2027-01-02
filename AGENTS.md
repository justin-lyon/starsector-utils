# Working on Mothballed

For people and coding agents. A Tauri 2 desktop app: Rust for files and storage, Vue 3 and Vuetify for everything on screen.

## Rules

- **Never add Starsector's files, or data made from them, to this repository.** They're licensed. `scripts/checkFiles.js` refuses anything it doesn't recognize, so a new kind of file has to be allowed there.
- Never write to the player's Starsector folder.
- Never commit the private update key or its password.
- JavaScript only, no TypeScript.
- Never edit a migration that has been released. Add a new one.
- Labels are in Title Case. Filters that leave things out start with "Exclude".

## Commands

| Command | What it does |
| --- | --- |
| `npm run tauri dev` | Runs the app. Close the installed app first: only one copy can be open, and they share a database |
| `npm run tauri build` | Builds an installer for the system you're on |
| `npm test` | Tests the front end. Tests that need game data use what the app has imported, and are skipped if there's none |
| `npm run lint` | Looks for mistakes in the front end with ESLint |
| `npm run format` | Lays out the front end's code with Prettier |
| `npm run check:files` | Checks that Git isn't tracking any game files |
| `npm run tauri icon app-icon.svg` | Makes the icons again |

To run one test file, use `npm test -- test/fleets.test.js`. To run one test, add part of its name: `npm test -- --test-name-pattern="new order" test/fleets.test.js`. For Rust, use `cargo test fleets_keep`.

In `src-tauri`, run `cargo test`, `cargo fmt` and `cargo clippy --all-targets -- -D warnings`. GitHub runs all the checks on pull requests, and one can't be merged into `main` until they pass. They don't run again after that.

## Where things are

| Path | What's in it |
| --- | --- |
| `src/api/backend.js` | Every call from Vue to Rust |
| `src/router/index.js` | Pages. Add one to `pages` and it appears on Home and in the navigation tray, in alphabetical order |
| `src/views`, `src/components` | Pages and their parts |
| `src/stores` | Pinia stores, for state that more than one page or component uses. `index.js` loads the ones kept in the database |
| `src/composables`, `src/directives` | The fitting in progress, dragging a list into a new order, and the details shown when hovering over an item |
| `src/utils` | Searches, fitting rules and labels |
| `src-tauri/src/commands` | What Vue can ask for |
| `src-tauri/src/db.rs`, `src-tauri/migrations` | The SQLite database: settings, fittings, fleets and favorites |
| `src-tauri/src/game` | Imports Starsector's data and pictures |
| `src-tauri/src/saves` | Reads campaigns |
| `src-tauri/capabilities` | What the window is allowed to do |

The app keeps its data outside the repository:

| | Database | Imported game data |
| --- | --- | --- |
| Windows | `%APPDATA%\io.jlyon.mothballed` | `%LOCALAPPDATA%\io.jlyon.mothballed\game-data` |
| macOS | `~/Library/Application Support/io.jlyon.mothballed` | `game-data` in the same folder |
| Linux | `~/.local/share/io.jlyon.mothballed` | `game-data` in the same folder |

## How it fits together

- Calls to Rust go through `src/api/backend.js` to a command in `src-tauri/src/commands`, a thin layer over `db.rs`, `game` or `saves`. A new command also has to be listed in `lib.rs`.
- Player data kept in the database goes through a store. Saved fittings and most fleet changes are stored before the screen changes. Drafts, favorites, and the order of fleets and what's in them change the screen first.
- The rules for what fits on a ship are only in `src/utils/fitting.js`. Rust stores fittings without checking them.
- An import builds the new data in a separate folder, then swaps it in, so a failed import leaves the old data alone.

## Easy to get wrong

- `main.js` loads the game data into `utils/startup.js` before it imports any page or store. Modules that read `startup` can't be imported earlier.
- The game data isn't in a store because it never changes while the app is open.
- Use a store as `fleets.list`, not `const { list } = useFleetsStore()`, which would stop following changes.
- The app used to be called Starsector Utils. `copy_from_starsector_utils` in `db.rs` copies the old database the first time Mothballed opens, so the old names there and in `lib.rs` have to stay. The `SSU1.` and `SSF1.` prefixes also date from then.
- The window is created in `lib.rs` after the database opens, not by `tauri.conf.json`.
- If the shape of the imported data changes, raise `DATA_VERSION` in `src-tauri/src/game/mod.rs`, so that the app imports again.
- The Fitting Planner shows what's in the game's data, and leaves out what only the game's code knows, such as flux totals and which hullmods conflict. Copies of that code go out of date. `src/utils/fitting.js` has three exceptions, because fittings break without them: Heavy Ballistics Integration's discount, the bays from Converted Hangar and Converted Cargo Bay, and the most vents and capacitors for each hull size.
- `src-tauri/src/game/hullmods.rs` has its own wording for a few descriptions that the import can't work out.
- A fitting over its ordnance points is kept as a draft, but it can't be saved, exported, imported or added to a fleet.
- Store tests stand in for Rust with `window.__TAURI_INTERNALS__.invoke`. `test/fleets.test.js` is an example.
- Tests that need game data import `test/gameData.js` before anything that uses the data. Set `MOTHBALLED_DATA` to use a `game-data` folder that isn't in the usual place.
- `scripts/licenses.js` collects the libraries' licenses into `dist/licenses.txt` during `tauri build`, for Settings to show. The dev app doesn't have them.
- Exported fittings start with `SSU1.`, and fleets with `SSF1.`. People share them, so old ones have to keep working. The format is in `src/utils/fittingCode.js`.

## Release

The version in `package.json` is the app's only version number.

1. In a pull request, run `npm version patch --no-git-tag-version` (or `minor`), and merge it into `main`.
2. On GitHub, run the **Release** action on `main`, the only branch it works on. It builds every installer into a draft.
3. Try the draft's installers, then publish it. GitHub makes the tag, and everyone's app offers the update.

**Build Windows**, **Build macOS** and **Build Linux** make an installer to try without releasing it. It's under **Artifacts** on the finished run.

## Updates

The app only installs updates signed with this project's key, which is separate from Windows and macOS code signing.

- The public key is `pubkey` in `src-tauri/tauri.conf.json`.
- The private key and its password are the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. If either is lost, copies people already have can't be updated.
- Releases hand that key to other people's actions, so the workflows use exact versions of them. Dependabot suggests newer ones once a year.
- The dev app never looks for updates. Set `VITE_PRETEND_UPDATE` to a version, such as `9.9.9`, to see one offered.
