# ui (Leptos)

Pages in `pages/`, one component per file; shared bits (`FormStatus`, `Auth`) at this level.
Routes are registered in `mod.rs`.

- Talk to the server only through `crate::api` server fns; prefer `ActionForm` so forms work before hydration.
- Show results with `FormStatus` (errors as `role="alert"`).
- Styling: plain CSS in `style/main.css`, BEM (`block__element--modifier`), no inline styles.
  The theme (Blocky) is the token block at the top: colors as `light-dark(light, dark)`, plus borders,
  radii, fonts. Components use only tokens, so a theme can be swapped later. Mode comes from the OS
  or `<html data-mode>` (`ModeSwitch`, cookie `tmq_mode`).
- Markdown from users (descriptions, rich-text answers): render only through `markdown::to_html`.
- Survey answers are kept as a browser draft (`draft.rs`) until sent. A control that sets its value
  from code must fire the usual event with `draft::notify`, or the draft misses it.
- Keep it accessible: labels wrap inputs, real buttons, `autocomplete` on credential fields.
