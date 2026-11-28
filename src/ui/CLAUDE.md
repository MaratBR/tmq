# ui (Leptos)

Pages in `pages/`, one component per file; shared bits (`FormStatus`, `Auth`) at this level.
Routes are registered in `mod.rs`.

- Talk to the server only through `crate::api` server fns; prefer `ActionForm` so forms work before hydration.
- Show results with `FormStatus` (errors as `role="alert"`).
- Styling: plain CSS in `style/main.css`, BEM (`block__element--modifier`), no inline styles
  (one exception: `site::color_style` sets the `--color-primary` token from data).
  Blocky is the base token block at the top: colors as `light-dark(light, dark)`, plus borders,
  radii, fonts. Station, Silk and Pane (the default theme) sit at the end, each under `:root[data-theme="…"]`: its tokens plus
  the few components whose shape differs. The site's theme (admin setting) is `<html data-theme>`.
  Components use tokens; the header stays transparent (on the page ground) in every theme. Mode comes from the OS
  or `<html data-mode>` (`ModeSwitch`, cookie `tmq_mode`).
- Every interface text comes from `lang_picker::texts()` (`crate::i18n::Texts`): add a field and
  a value in each language file, never a literal in a view. Show errors with `ApiError::message`.
  Language comes from `<html lang>` (`LangPicker`, cookie `tmq_lang`); picking one reloads the page.
- Markdown from users (descriptions, rich-text answers): render only through `markdown::to_html`.
- Survey answers are kept as a browser draft (`draft.rs`) until sent. A control that sets its value
  from code must fire the usual event with `draft::notify`, or the draft misses it.
- Keep it accessible: labels wrap inputs, real buttons, `autocomplete` on credential fields.
