# Design

Use Tailwind CSS v4 utilities and shadcn-svelte source-local components as the shared UI system. Keep the app dark-only with an AMOLED black base, charcoal surfaces, off-white text, and a compact set of CSS variables for palette and shape tokens. Prefer surface contrast over borders; reserve outlines for inputs. Customize generated components to the shared tokens instead of introducing a second visual system.

Use muted lime for primary actions and warm coral for warning or destructive states. Keep navigation and project labels mostly neutral. Use the system font and Phosphor icons, importing only what is used. Curated Area and Project colors are record metadata; they do not expand the global theme controls.

The shell has Act, Time, and View as the three product tabs. Act keeps Areas, Projects, and Tasks as distinct screens. Time and View show their future destinations without suggesting those features are already available. Diagnostics stays in a development utility position outside the three main tabs.

## Controls

- Use shadcn-svelte Button variants and sizes consistently. Keep controls compact, with restrained pill corners and clear primary/secondary hierarchy.
- Search is unfilled, has a rounded outline, and a leading search icon.
- Checkboxes are circular, filled, and have a visibly thick border.
- Keep sidebar navigation compact. Layouts may vary by screen and should not be forced into symmetry or a repeated template.

Use Tailwind utilities for routine layout and shadcn-svelte source-local components for shared controls. Plain CSS with variables remains appropriate for component-specific behavior. Avoid adding a runtime UI framework or decorative elements without purpose.

Use icons without visible labels for common actions (create, edit, close, flag, complete, delete, and navigation). Every icon-only control needs an accessible name and a tooltip where the action is not obvious. Keep text labels for destructive confirmations and unfamiliar choices.

The Areas and Projects screens use a compact section switcher, one searchable list, and an inline detail editor so the same actions fit desktop and narrow phone screens. Context labels include short IDs where duplicate names could be ambiguous. The finalized product scope and navigation decisions are in `docs/plans/02-areas-projects-tasks.md`.
