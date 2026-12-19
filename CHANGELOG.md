# Changelog

## Unreleased

- The extension is open source (MIT); the Passcraft host it downloads stays proprietary.
- A failed download of the Passcraft host shows in Zed's language server status (not only in
  its log), says how to retry, and leaves no partial download behind.

## 0.1.0 (2026-12-19)

First version: everything Passcraft for VS Code 0.8.0 does, in Zed.

- The Passcraft panel in the browser, beside Zed: the Tracks, and a course's Task beside the
  Preview over the Passcraft terminal (resizable; the right side can be hidden).
- Courses set up from the site's course pages (or **Open in Zed** links) in `~/Passcraft/<course>`,
  opened in Zed, and handed over to the window that opens them.
- Every kind of course and check from the VS Code engine 0.8.0: React, JavaScript and TypeScript
  (Vite + Vitest), Next.js, Node.js scripts, servers and tests, Rust, and Laravel Rust apps with
  their database, sessions and Inertia pages.
- Saving in Zed checks; **Open** and **Create** open files in Zed.
- Commands as code actions (Cmd+. / Ctrl+.).
- Sign in through the browser (a loopback hand-back), shared by every Zed window.
