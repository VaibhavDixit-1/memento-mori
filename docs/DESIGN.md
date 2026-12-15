# Design

Minimal, flat, dark-only UI. Use an AMOLED black base (`#000`) with charcoal surfaces near `#131313`, off-white text, and a small set of CSS variables for colors, spacing, type, and radii. Prefer surface contrast over borders; reserve outlines for controls that need to read as input.

Use two contrasting accents sparingly: muted lime for the active timer and primary action, warm coral for warning or destructive states. Keep navigation and project labels mostly neutral. Use the system font and Phosphor icons, importing only what is used.

## Controls

- Buttons use fills that reflect their priority and pill corners sized about half their height. Keep vertical padding much smaller than horizontal padding.
- Search is unfilled, has a rounded outline, and a leading search icon.
- Checkboxes are circular, filled, and have a visibly thick border.
- Keep sidebar navigation compact. Layouts may vary by screen and should not be forced into symmetry or a repeated template.

Use shadcn-svelte for reusable, source-local components where it saves repeated work. Keep its Tailwind theme aligned with these tokens and customize generated components to this direction; do not copy its defaults blindly. Plain CSS with variables remains appropriate. Avoid heavy component libraries and decoration without a purpose.

Screen placement and exact content remain open for design review. The mockup's component IDs are review aids, not production UI.
