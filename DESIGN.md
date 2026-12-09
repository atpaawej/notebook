# Notebook desktop design

Notebook uses a dark-only, neutral interface. The writing surface stays quiet;
navigation and controls become brighter only where they need to be found.

The palette and rounded control direction were informed by the dark Midnight
skin in [DuskBot](https://github.com/DuskBotAI/duskbot/blob/main/src/styles.css).
Notebook's native egui implementation is independently written; DuskBot's
React components are not included. DuskBot is distributed under a separate
noncommercial license and is not MIT-licensed.

## Native primitives

- `src/design.rs` defines dark surfaces, text colors, control states and note rows.
- Use filled, rounded controls for actions and a quiet full-width row for notes.
- Keep editor content visually dominant and preserve visible focus and hover.
- Use short motion only for spatial changes; the folder panel offers a
  session-only Reduce motion switch. System preference integration is pending.

The source uses Geist. Notebook currently uses egui's default typeface; typography
and native accessibility still need visual and assistive-technology testing.
