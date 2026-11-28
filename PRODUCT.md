# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
General-purpose; no single audience yet. Two sides on every install:
- **Owners** sign in, make surveys in the editor, share the link, read responses. Admins also run site settings.
- **Respondents** open a link `/s/<key>`, often on a phone or inside an iframe, answer, and leave. No account needed.

Both sides matter equally.

## Product Purpose
Self-hosted survey site: make surveys, share them, read answers. Success is a respondent finishing without friction and an owner trusting what they collected.

## Positioning
One Rust binary plus SQLite that someone runs on their own server. Pages work before the script loads (server-rendered forms), drafts survive reloads, and the owner keeps the data.

## Operating Context
- Survey links take `mode=slides`, `mode=sectioned` and `focus=1` (no header, small margins); embedded in iframes down to about 320px.
- Interface in English and Russian; survey content in any language (samples in English, Chinese, Russian).
- Light and dark mode: from the OS, or the visitor's choice (cookie).
- Admins set site name, sign-ups, search visibility, primary color, and whether surveys may have their own color.

## Capabilities and Constraints
- Question kinds include choice, switch, number, text, rich text (Markdown), files; conditional questions.
- Styling is plain CSS with BEM and theme tokens; a theme decides the look, the user only picks light or dark.
- Theme must honor the admin primary color and per-survey colors; text on primary picks dark or light by itself.
- No inline styles except the primary-color token.

## Brand Commitments
- Name: tmq. Voice: short plain sentences ending with a period.
- Default theme so far: Blocky (flat paper cards, 2px ink borders, square corners).
- Must not feel playful or gimmicky, and must stay light: no heavy fonts, big images or lots of animation.

## Evidence on Hand
Sample surveys seeded on first start: `/s/0` (en), `/s/1` (zh), `/s/2` (ru), `/s/3` conditional. No testimonials or customers; do not invent any.

## Product Principles
1. Answering comes first: nothing on a survey page competes with the question.
2. Works everywhere: phones, iframes, no script, any language.
3. The owner's color is the brand; the theme is the frame.
4. Light by default: small payloads, quiet motion.
