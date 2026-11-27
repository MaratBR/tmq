# ui (Leptos)

Pages in `pages/`, one component per file; shared bits (`FormStatus`, `Auth`) at this level.
Routes are registered in `mod.rs`.

- Talk to the server only through `crate::api` server fns; prefer `ActionForm` so forms work before hydration.
- Show results with `FormStatus` (errors as `role="alert"`).
- Styling: plain CSS in `style/main.css`, BEM (`block__element--modifier`), minimalist; a redesign comes later.
  Use the `:root` custom properties, no inline styles.
- Markdown from users (descriptions, rich-text answers) must be sanitized when rendered.
- Keep it accessible: labels wrap inputs, real buttons, `autocomplete` on credential fields.
