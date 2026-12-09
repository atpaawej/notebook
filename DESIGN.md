# Notebook desktop design

Notebook uses a dark-only, neutral interface. The writing surface stays quiet;
navigation and controls become brighter only where they need to be found.

The current direction takes inspiration from
[Zeron's native dark theme](https://github.com/zeronsh/zeron/blob/main/apps/zgx/ui/ds/themes/zeron-dark.json)
and its [button](https://github.com/zeronsh/zeron/blob/main/apps/zgx/ui/ds/button.luau),
[list row](https://github.com/zeronsh/zeron/blob/main/apps/zgx/ui/ds/list_row.luau),
and [motion](https://github.com/zeronsh/zeron/blob/main/apps/zgx/ui/ds/motion.luau)
primitives. Zeron uses Luau and its own native UI runtime; Notebook implements
its own egui controls rather than bundling those components.

## Native primitives

- `src/design.rs` defines dark surfaces, text colors, control states and note rows.
- Reserve filled controls for prominent actions; use quiet controls and rows elsewhere.
- Put the editor in a subtly outlined inset surface with a comfortable text measure.
- Keep note rows left-aligned and compact, with one title and an optional preview.
- Keep the note list searchable with Ctrl/Command+F and show clear empty results.
- Keep editor content visually dominant and preserve visible focus and hover.
- Use short motion only for spatial changes; the folder panel offers a
  session-only Reduce motion switch. System preference integration is pending.

The source uses Geist. Notebook currently uses egui's default typeface; typography
and native accessibility still need visual and assistive-technology testing.
