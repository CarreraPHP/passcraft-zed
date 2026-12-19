# Passcraft for Zed

Learn React, JavaScript, TypeScript, Node.js, Rust and Laravel Rust by building real projects on
your own machine, with a tutor beside your code. Pick a course, write the code in Zed, and every
time you save, Passcraft checks it and tells you what to do next.

## How it works

- **The Passcraft panel** opens in your browser, beside Zed: the same tracks as on
  [passcraft.dev](https://passcraft.dev). Pick a track and a course there.
- **Passcraft sets the project up** in a folder on your machine (`~/Passcraft/<course>` by
  default), opens it in Zed and installs it with npm (or builds it with cargo). The panel then
  shows the course: the task on the left, your running app (the Preview) and the Passcraft
  terminal on the right. Your code is in Zed.
- **Save to check.** Each course is a list of scenarios. Saving a file in Zed runs the checks
  against your real code; a failing step says what it expected, and hints go from a nudge to almost
  the answer. **Open** in the task opens the file in Zed.
- **Move on.** A passed scenario shows what good code looks like there, then unlocks the next.
  Your progress is saved to your Passcraft account and shows on the site too.

Node.js and Rust courses run your programs with your own Node or Rust: no app or preview, just the
task and the terminal.

## What you need

- Zed, with its `zed` command line (in Zed: **cli: install**), so Passcraft can open projects
- [Node.js](https://nodejs.org) 22.12 or newer (the React, JavaScript and TypeScript courses also
  run on 20.19); Rust courses need [rustup](https://rustup.rs)
- Chrome, Edge, Firefox or another browser that keeps sign-ins in frames (partitioned cookies)
- A Passcraft account: **Sign in** in the panel opens a new tab, where you sign in and press
  **Connect Zed**

## Starting

Open any file in Zed, open the code actions (**Cmd+.** on macOS, **Ctrl+.** elsewhere) and pick
**Passcraft: Browse tracks**. When Zed opens a course's folder, the panel opens by itself.

Course pages on passcraft.dev also have **Open in Zed** once Zed is connected to your account
(it works while Zed has a Passcraft course or file open).

## Commands

In Zed's code actions (**Cmd+.** / **Ctrl+.**):

| Command | |
| --- | --- |
| Passcraft: Open the panel | The panel, on the course or the Tracks |
| Passcraft: Browse tracks / Start course | The Tracks, to pick a course |
| Passcraft: Continue course | This folder's course, in the panel |
| Passcraft: Reset layout | Task, Preview and terminal back in their places |
| Passcraft: Show the Passcraft terminal / Show the preview | The right side of the panel |
| Passcraft: Start / Stop the dev server | Your app, for courses that have one |
| Passcraft: Reload the task | The task page again |
| Passcraft: Sign in / Sign out | Your Passcraft account |

In the panel's terminal, **Enter** starts the dev server and **Ctrl+C** stops what runs.

## Settings

In Zed's `settings.json`:

```json
{
  "lsp": {
    "passcraft": {
      "settings": {
        "projectsFolder": "~/Passcraft",
        "nodePath": "node",
        "rustPath": "",
        "startDevServer": true,
        "openPanelOnStartup": true,
        "openTracksOnStartup": true,
        "zedPath": ""
      }
    }
  }
}
```

| Setting | Default | |
| --- | --- | --- |
| `projectsFolder` | `~/Passcraft` | Where new course projects go |
| `nodePath` | `node` | The Node.js for your app, if the one Passcraft finds (PATH, nvm, fnm, Volta, Homebrew) isn't right |
| `rustPath` | | For Rust courses: the folder with the cargo and rustc to use |
| `startDevServer` | on | Start your app when a course opens |
| `openPanelOnStartup` | on | Open the panel when Zed opens a course's folder |
| `openTracksOnStartup` | on | The panel starts on the Tracks (with **Continue course**); off: straight into the course |
| `zedPath` | | Zed's command line, if Passcraft can't find `zed` |

## Your data

Passcraft talks only to [passcraft.dev](https://passcraft.dev). The panel is served from your own
machine (127.0.0.1) and works only with the link Zed opens. Your sign-in is kept in
`~/.config/passcraft/zed-sessions.json`, readable only by you. When Passcraft checks your code, it
saves the steps you passed and your course's source files to your account, so your progress and
code follow you to the site. It doesn't collect telemetry.

## How this extension works

Zed extensions can't show panels or run a terminal, so this extension (Rust compiled to
WebAssembly, `src/lib.rs`) only starts the **Passcraft host** as a language server for your
course's files. The host is downloaded once per extension version from
`https://passcraft.dev/zed/passcraft-host-<version>.tar.gz` and runs with Zed's own Node. It runs
your app and the checks, opens files in Zed, and serves the Passcraft panel on 127.0.0.1.

To run the extension from source: install Rust with the `wasm32-wasip2` target
(`rustup target add wasm32-wasip2`), then in Zed run **zed: install dev extension** and pick this
folder.

## Licence

This extension (everything in this repository) is under the MIT licence: see LICENSE. The
Passcraft host it downloads is proprietary, comes with its own licence and isn't part of this
repository. xterm.js (MIT) is included in the host.
