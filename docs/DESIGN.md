# Design

Use Tailwind CSS v4 utilities and shadcn-svelte source-local components as the shared UI system. This is a desktop-first personal productivity app that must still feel native and deliberate on a phone, not a responsive marketing website. Keep the app dark-only with an AMOLED black base, charcoal surfaces, off-white text, and a compact set of CSS variables for palette and shape tokens. Prefer surface contrast over borders; reserve outlines for inputs. Customize generated components to the shared tokens instead of introducing a second visual system.

Use muted lime for primary actions and warm coral for warning or destructive states. Keep navigation and project labels mostly neutral. Use the system font and Phosphor icons, importing only what is used. Curated Area and Project colors are record metadata; they do not expand the global theme controls.

The shell has Act, Time, and View as the three product tabs. Act keeps Areas, Projects, and Tasks as distinct screens. Time and View show their future destinations without suggesting those features are already available. Diagnostics stays in a development utility position outside the three main tabs.

## Controls

- Use shadcn-svelte Button, Input, ToggleGroup, Card, Badge, Tooltip, Alert, and other local components where their patterns fit. Every screen must share their interaction and visual states. Keep controls compact, with restrained corners and clear primary/secondary hierarchy.
- Search is unfilled, has a rounded outline, and a leading search icon.
- Checkboxes are circular, filled, and have a visibly thick border.
- Keep sidebar navigation compact. Layouts may vary by screen and should not be forced into symmetry or a repeated template.

Use Tailwind utilities for routine layout and shadcn-svelte source-local components for shared controls. Plain CSS with variables remains appropriate for component-specific behavior. Avoid adding a runtime UI framework or decorative elements without purpose.

Use imported Phosphor icon components, never Unicode characters, emoji, or initials as action icons. Use icons without visible labels for common row actions (create, edit, close, flag, complete, delete, restore). Give every icon-only control a specific accessible name and a tooltip. Navigation keeps concise visible labels so destinations remain clear. Icon pickers render each actual icon and an accessible name.

## Screen composition

- Use a stable application frame: quiet left navigation on wide screens, compact bottom navigation on phones, and a consistent content width with meaningful page titles.
- Treat Areas, Projects, and Tasks as working surfaces. Use clear list rows, restrained metadata, and compact action affordances. Avoid decorative cards around every item and avoid generic hero/marketing layouts.
- Editors use shared field spacing, labels, inputs, selects, and grouped choices. Color choices are visible swatches with a distinct selected state; icon choices show real icons.
- Empty, loading, and error states use shared components and specific next actions. Destructive actions remain text-confirmed.
- Check the real rendered app at desktop and phone widths. A successful build alone does not establish that a visual change looks right.

The Areas and Projects screens use a compact section switcher, one searchable list, and an inline detail editor so the same actions fit desktop and narrow phone screens. Context labels include short IDs where duplicate names could be ambiguous. The finalized product scope and navigation decisions are in `docs/plans/02-areas-projects-tasks.md`.
