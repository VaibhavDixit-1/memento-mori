# Design

Minimal, flat, dark-only UI. Use an AMOLED black base (`#000`) with charcoal surfaces near `#131313`, off-white text, and a small set of CSS variables for the shared palette and shape tokens. Prefer surface contrast over borders; reserve outlines for controls that need to read as input. Dark-only is a confirmed v1 product constraint.

Use muted lime for primary actions and warm coral for warning or destructive states. Keep navigation and project labels mostly neutral. Use the system font and Phosphor icons, importing only what is used. Curated Area and Project colors are record metadata; they do not expand the global theme controls.

The shell has Act, Time, and View as the three product tabs. Act keeps Areas, Projects, and Tasks as distinct screens. Time and View show their future destinations without suggesting those features are already available. Diagnostics stays in a development utility position outside the three main tabs.

## Controls

- Buttons use fills that reflect their priority and pill corners sized about half their height. Keep vertical padding much smaller than horizontal padding.
- Search is unfilled, has a rounded outline, and a leading search icon.
- Checkboxes are circular, filled, and have a visibly thick border.
- Keep sidebar navigation compact. Layouts may vary by screen and should not be forced into symmetry or a repeated template.

Use shadcn-svelte for reusable, source-local components where it saves repeated work. Keep its Tailwind theme aligned with these tokens and customize generated components to this direction; do not copy its defaults blindly. Plain CSS with variables remains appropriate. Avoid heavy component libraries and decoration without a purpose.

The Areas and Projects screens use a compact section switcher, one searchable list, and an inline detail editor so the same actions fit desktop and narrow phone screens. Context labels include short IDs where duplicate names could be ambiguous. The finalized product scope and navigation decisions are in `docs/plans/02-areas-projects-tasks.md`.
