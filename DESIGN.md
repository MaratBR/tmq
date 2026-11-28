---
name: tmq
description: Self-hosted surveys in one quiet frame; the owner's color is the brand, the theme is the frame.
colors:
  primary: "#2f5bea"
  on-primary: "oklch(from var(--color-primary) clamp(0.15, (0.68 - l) * 1000, 1) 0 0)"
  blocky-bg: "light-dark(#ecece7, #0f0f0e)"
  blocky-surface: "light-dark(#fff, #1c1c1a)"
  blocky-surface-line: "light-dark(#c4c4bc, #3a3a36)"
  blocky-field: "light-dark(#fff, #141413)"
  blocky-line: "light-dark(#1c1c1a, #edede8)"
  blocky-text: "light-dark(#1c1c1a, #edede8)"
  blocky-lead: "light-dark(#4f4f4a, #c4c4bc)"
  blocky-muted: "light-dark(#5e5e58, #a3a39b)"
  blocky-hover: "light-dark(#e6e6e0, #2a2a27)"
  blocky-code: "light-dark(#efefeb, #2e2e2b)"
  station-bg: "light-dark(#eceef0, #0d0f11)"
  station-surface: "light-dark(#fff, #171a1d)"
  station-surface-line: "light-dark(#d5d9dd, #2b3034)"
  station-field: "light-dark(#fff, #101315)"
  station-line: "light-dark(#838a91, #737b83)"
  station-ink: "light-dark(#15171a, #eef0f2)"
  station-on-ink: "light-dark(#fff, #101315)"
  station-text: "light-dark(#15171a, #e6e9ec)"
  station-lead: "light-dark(#40464c, #c2c8cd)"
  station-muted: "light-dark(#555c63, #9da5ac)"
  station-hover: "light-dark(#f3f4f6, #1f2326)"
  station-code: "light-dark(#eef0f2, #24282c)"
  text-strong: "light-dark(#000, #fff)"
  error: "light-dark(#b3261e, #ff8a80)"
  on-error: "light-dark(#fff, #141413)"
  success: "light-dark(#1e6b34, #7dd48f)"
  blocky-warning-surface: "light-dark(#ffe6a0, #3a2f0c)"
  station-warning-surface: "light-dark(#fff1c2, #3a3010)"
typography:
  display:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "2.5rem"
    fontWeight: 800
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "1.5rem"
    fontWeight: 800
    lineHeight: 1.2
    letterSpacing: "-0.01em"
  title:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "1.0625rem"
    fontWeight: 700
    lineHeight: 1.4
  lead:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "1.25rem"
    fontWeight: 400
    lineHeight: 1.5
  body:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 600
    lineHeight: 1.5
    fontFeature: "\"tnum\""
  mono:
    fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace"
    fontSize: "0.875rem"
    lineHeight: 1.65
rounded:
  blocky-control: "2px"
  blocky-card: "4px"
  station-control: "4px"
  station-card: "8px"
spacing:
  grid: "8px"
  space: "16px"
  section: "32px"
  page-top: "48px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.blocky-control}"
    padding: "0 36px"
    height: "52px"
  button-primary-station:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.station-control}"
    padding: "0 32px"
    height: "48px"
  button-secondary:
    backgroundColor: "{colors.blocky-surface}"
    textColor: "{colors.blocky-text}"
    rounded: "{rounded.blocky-control}"
    padding: "0 36px"
    height: "52px"
  textbox:
    backgroundColor: "{colors.blocky-field}"
    textColor: "{colors.blocky-text}"
    rounded: "{rounded.blocky-control}"
    padding: "0 14px"
    height: "48px"
  textbox-station:
    backgroundColor: "{colors.station-field}"
    textColor: "{colors.station-text}"
    rounded: "{rounded.station-control}"
    padding: "0 14px"
    height: "48px"
  choice-checked:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.blocky-control}"
  choice-checked-station:
    backgroundColor: "{colors.station-ink}"
    textColor: "{colors.station-on-ink}"
    rounded: "{rounded.station-control}"
    height: "48px"
  card:
    backgroundColor: "{colors.blocky-surface}"
    rounded: "{rounded.blocky-card}"
    padding: "24px"
  card-station:
    backgroundColor: "{colors.station-surface}"
    rounded: "{rounded.station-card}"
    padding: "24px"
  section-number:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.blocky-control}"
    size: "44px"
  section-number-station:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.station-control}"
    size: "40px"
---

# Design System: tmq

## Overview

**Creative North Star: "The Owner's Color in a Quiet Frame"**

tmq is one system with two frames. Every page is built from the same BEM blocks (header, page, card, field, textbox, choice, stepper, switch, editor, upload, button, survey, builder, admin) and every component reads only theme tokens. A theme redefines the tokens on `<html data-theme>` and restyles the few components whose shape differs; markup and copy never change. Light and dark are not themes: each color token is `light-dark(light, dark)`, and `color-scheme` picks the side from the OS or the visitor's `<html data-mode>`.

**Blocky** (the default, `data-theme="blocky"` or absent) is flat paper on a soft edge: warm grey ground, white sheets with a 2px light edge, 2px ink borders on controls, nearly square corners, and buttons that rise off the paper on a hard ink shadow and sink back when pressed. **Station** (`data-theme="station"`) is Swiss wayfinding: a cool signal-grey ground, white panels with no visible edge, square platform plates in the primary color, 1px grey fields that turn into a 2px ink line on focus, and on wide screens a survey drawn as one route line with a stop per section.

Both frames are light: one vendored variable font, no images, quiet transitions under 0.2s, and every transition switched off under `prefers-reduced-motion`. The admin's primary color, and a survey's own color when allowed, is the brand; the theme only frames it.

**Key Characteristics:**
- One component vocabulary, two token sets; themes are proper names (Blocky, Station), the same in every language.
- `--color-primary` comes from site or survey settings; `--color-on-primary` is derived from it.
- The header sits on the page ground with no bar in every theme.
- Inter, weight 800 with negative tracking for titles, tabular numerals for counts.
- Flat surfaces; depth comes from borders and tone, plus Blocky's hover lift.

## Colors

A neutral ground and ink in each theme carry everything; the one chromatic voice is the owner's primary.

### Primary
- **Owner Primary** (`--color-primary`, default #2f5bea): the only accent. The server sets it from the admin's primary color as an inline `--color-primary` declaration (the one inline style allowed), and `.survey--tinted` overrides it per survey. Used for primary buttons, section number plates, the selection highlight, the caret, link-button underlines and, in Blocky, focus outlines and checked tiles.
- **On Primary** (`--color-on-primary`): computed in OKLCH from the primary: near-black on light primaries, white on dark ones (threshold L 0.68). Redeclared on every element that overrides `--color-primary`, because a custom property resolves `var()` where it is declared.

### Neutral (Blocky)
- **Paper Ground** (blocky-bg): page background, warm grey.
- **Sheet** (blocky-surface) and **Sheet Edge** (blocky-surface-line): cards and their 2px edge; also the header link hover fill.
- **Field White** (blocky-field): inputs, tiles, steppers, editors.
- **Ink** (blocky-line): 2px control borders, the hover-lift shadow, the selected editor tab. Same value as body text.
- **Lead** and **Muted**: secondary prose and hints.

### Neutral (Station)
- **Signal Grey** (station-bg): cool page ground; also the fill of an unreached section plate and route stop.
- **Panel** (station-surface): cards with a transparent border. **Divider** (station-surface-line): header link outlines, editor bars, stepper dividers.
- **Field Edge** (station-line): 1px field borders, tuned to 3:1 against white and the dark field.
- **Station Ink** (station-ink, with station-on-ink): the focus line, hover borders, the selected choice tile, the selected editor tab, the avatar chip, the intro sign band.

### Status
- **Error** (with on-error): missing-answer edge, danger buttons and headings, remove hovers. **Success**: form confirmation text. **Warning Surface** (one per theme): repeat-submission and builder warnings, the signed-in note.

### Named Rules
**The Owner's Color Rule.** Nothing hardcodes the accent. Components read `--color-primary` and `--color-on-primary`; text on primary is never set by hand.

**The Route Only Rule (Station).** In Station the primary means route and selection only: section plates, route line and stops, primary buttons, a checked tile's mark, the brand plate, the selection highlight. Focus, hover and the selected tile body use Station Ink instead.

## Typography

**Display Font:** Inter (with system-ui, -apple-system, Segoe UI, sans-serif)
**Body Font:** Inter
**Label/Mono Font:** ui-monospace, SFMono-Regular, Menlo (code and the Markdown editor)

**Character:** One variable sans, heavy and tight at the top, plain below. Inter is vendored on purpose (OFL, Latin, Cyrillic, Greek and Vietnamese subsets, normal and italic) so Russian and other scripts render the same everywhere and the payload stays small.

### Hierarchy
- **Display** (800, 2.5rem, 1.1, -0.02em; -0.03em in Station; 2rem under 30rem; balanced wrap): page titles (home, auth, account, survey, notice, admin, surveys).
- **Headline** (800, 1.5rem, 1.2, -0.01em): account, admin and builder section headings; Markdown h1/h2.
- **Title** (700, 1.0625rem, 1.4): field and question labels; 800 for builder subheadings and home point titles.
- **Lead** (400, 1.25rem, 1.5): the home lead line.
- **Body** (400, 1rem, 1.5; 1.6 in notices and Markdown): prose and answers.
- **Label** (600, 0.875rem): hints, progress, counts, stat labels; tabular numerals wherever digits line up (progress, counts, stats, stepper, Station plates).

### Named Rules
**The Heavy Top Rule.** Weight 800 belongs to titles, headings, plates, the brand and the avatar. Controls use 600 to 700; prose stays at 400.

## Layout

A single centred column (`max-width: 43.75rem`) with `--space` (1rem) gutters, 3rem above and 4.5rem below, sections 2rem apart. Focus mode (`?focus=1`) drops the header and shrinks the margins to 1rem for iframes. One breakpoint does most of the work: under 30rem titles drop to 2rem, cards tighten to 1.25rem padding, header links keep only their glyph or label, and admin stats stack one per row. Paged and slides modes keep the same column; the survey title drops to 1.75rem.

Station keeps the column and adds a wide-screen route (64rem and up): a 4px route line 3rem left of the column, a 1.5rem stop at each section beside its plate, and a square terminus at the footer's Submit. The stop and plate of the section holding focus fill, and passed ones stay filled.

**The 8px Grid Rule (Station).** Every size and gap Station sets is a multiple of 8px: 4rem header, 2.5rem links and plates, 3rem buttons and tiles, 2rem button padding, 1.5rem stops, 8px card radius.

## Elevation & Depth

Both themes are flat at rest. Depth comes from tone (ground, sheet, field) and borders. Blocky adds one structural motion: primary, danger, secondary buttons and the account chip translate (-3px, -3px) over a hard ink shadow on hover, only on real pointers, and snap back on press (0.04s). Fields, tiles and editors in Blocky thicken their edge with an inset 1px ring instead. Station turns `--lift`, `--lift-shadow` and `--hover-ring` off entirely; its states are printed marks: border colour changes, an inset ink line on focus, a darker fill on hover.

### Shadow Vocabulary
- **Blocky Lift** (`box-shadow: 3px 3px 0 var(--color-line)` with `transform: translate(-3px, -3px)`): button and account-chip hover; also the resting shadow of the Blocky language menu.
- **Blocky Hover Ring** (`box-shadow: inset 0 0 0 1px currentColor`): field, tile, stepper, editor, switch hover.
- **Station Focus Line** (`border-color: ink; box-shadow: inset 0 0 0 1px ink`): textbox, stepper, editor focus, reading as a 2px ink line.

### Named Rules
**The No Lift Rule (Station).** Station has no offset or lifting shadows. Hover darkens a fill (`color-mix` with 12% black) or inks a border; press dims to brightness 0.88.

## Shapes

Blocky is nearly square: 2px controls, 4px cards, square choice marks and switch thumb, 2px borders throughout, a dashed 2px ink border for the upload zone. Station softens slightly but stays geometric: 4px controls, 8px panels, 2px choice marks and switch thumb, 1px field edges. Its intro panel is a sign: square top under an 8px ink band (a mid-grey band in dark), rounded only at the bottom. Round shapes are reserved for radio marks and Station's route stops; the terminus is square.

## Components

### Buttons
- **Shape:** Blocky 2px (3.25rem tall, 2.25rem padding); Station 4px (3rem tall, 2rem padding).
- **Primary:** owner primary with on-primary text, weight 700. **Danger:** error with on-error.
- **Hover / Focus:** Blocky lifts on an ink shadow and sinks on press; Station darkens 12% and dims on press. Focus is a 2px outline offset 2px, primary in Blocky and ink in Station.
- **Secondary:** sheet fill with an inset ink border (2px Blocky, 1px Field Edge in Station, ink on hover). **Outline:** compact field-coloured button for builder actions. **Link:** bare text whose 2px underline turns primary on hover. Disabled at opacity 0.4.

### Cards / Containers
- **Corner Style:** 4px Blocky, 8px Station.
- **Background:** sheet / panel.
- **Shadow Strategy:** none (see Elevation).
- **Border:** Blocky 2px Sheet Edge; Station transparent. The intro card carries an 8px top band: primary in Blocky, Station Ink in Station. A missing answer takes an error edge (inset 4px left bar in Blocky, full 1px ring in Station).
- **Internal Padding:** 1.5rem (1.25rem under 30rem); intro 2rem 1.75rem.

### Inputs / Fields
- **Style:** field white, 3rem tall, 0.875rem side padding; 2px ink border in Blocky, 1px Field Edge in Station.
- **Focus:** Blocky a 2px primary outline; Station a 2px ink line in place of the border.
- **Error / Disabled:** a disabled form fieldset fades fields to 0.5.
- The stepper, Markdown editor (write/preview tabs, toolbar, mono input) and colour input share the field frame; the selected editor tab inverts to ink.

### Choice Tiles
- **Style:** radio and checkbox tiles in an auto-fill grid (12.5rem min), field white with the field border, native input visually hidden.
- **State:** checked fills primary in Blocky; in Station the tile turns ink and only its mark takes the primary.

### Switch
- On/off track (3.5rem wide) with a square thumb; checked fills primary with an on-primary thumb.

### Navigation
- **Header:** transparent, on the page ground, no bar, in every theme. Brand at 1.25rem/800; Blocky fills it primary on hover, Station sets a 1.5rem primary plate beside it. Links and tool buttons are soft grey fills in Blocky and 1px outlines that fill white with an ink edge in Station. The account chip shows the name's initial on a primary (Blocky) or ink (Station) square. Language picker is a details menu; mode switch offers the mode not in use.

### Section Plates and Route (signature)
- Section numbers sit on square plates (2.75rem Blocky, 2.5rem Station, weight 800). Blocky plates are solid primary. Station plates ahead of you are outlined with a 3px primary inset on the ground; the current and passed ones fill. On wide screens Station joins them into the route line described in Layout.

## Do's and Don'ts

### Do:
- **Do** style every component from tokens only, so a new theme is a token block plus a few shape overrides under `:root[data-theme="<code>"]`.
- **Do** read the accent from `--color-primary` and text on it from `--color-on-primary`; redeclare on-primary wherever primary is overridden.
- **Do** write every color as `light-dark(light, dark)` so both modes come from one declaration.
- **Do** keep the header transparent on the page ground in every theme.
- **Do** keep Station sizes and gaps on the 8px grid.
- **Do** give themes proper names that stay the same in every language.
- **Do** keep Inter, vendored, as the only text face.

### Don't:
- **Don't** add a header bar or header background in any theme.
- **Don't** hardcode an accent color or pick text-on-primary by hand.
- **Don't** use the primary in Station for focus, hover or anything but route and selection.
- **Don't** use offset or lifting shadows in Station.
- **Don't** add inline styles beyond the primary-color token.
- **Don't** translate theme names.
