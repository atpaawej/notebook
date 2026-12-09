# Notebook

Notebook is an open-source, local-first desktop notes prototype for people and
agents. It runs locally; it does not use a cloud account or network service.
Notes are stored in a SQLite database, not Markdown files.

## Run

Install Rust and the platform's native windowing and OpenGL development
dependencies, then run:

```sh
cargo run --release
```

The window is dark-only. Use **New note** or Ctrl/Command+N to create a note.
Use Ctrl/Command+F to focus note search.
The folder panel can be toggled with the Folders button. Enter a folder name in a
note to make it available in the folder panel. Add text, heading, bullet and
checklist blocks with the Insert menu; clear a block and right-click it to remove it.
This initial editor does **not** yet
support inline bold, italic, links, or a full Apple Notes-style rich text editor.
The folder panel includes a **Reduce motion** option for this session.

The database lives in the OS-local application data directory. Set
`NOTEBOOK_DB` to choose another database file; use the same value for the app
and CLI. Back up using `notebook export` or SQLite's online backup tools;
copying only the database file while it is open may omit WAL data.

## CLI and agents

```sh
cargo run --release -- create --title "Ideas" --body "First thought"
cargo run --release -- list ideas
cargo run --release -- read NOTE_ID
cargo run --release -- append NOTE_ID --revision 1 --text "Another thought"
cargo run --release -- write NOTE_ID --revision 2 --body "Replacement text"
cargo run --release -- export > notebook-backup.json
```

Commands that return notes output JSON, including stable IDs, blocks, and
revisions. Read the current revision before writing. A stale write fails rather
than overwriting another edit. `write` replaces all blocks with a plain paragraph;
use `append` to preserve existing formatting. Delete is permanent and requires
the current revision. The desktop app polls the database for updates; if a
save conflicts, copy the visible draft before reloading.

The JSON export contains the note fields and structured blocks. Import/restore
and Markdown import/export are not implemented yet. See
[`skills/notebook/SKILL.md`](skills/notebook/SKILL.md) for agent instructions.

## Current limitations

This is an early prototype, not a complete v1: rich inline formatting,
undo/trash, full keyboard accessibility, import/restore, and Markdown
import/export remain to be built. Native platform and accessibility testing
is still needed. Never treat an untested JSON export as your only backup.

## Development

```sh
cargo test
cargo fmt --check
```

Licensed under [MIT](LICENSE).
