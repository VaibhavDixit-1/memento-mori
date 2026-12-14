# Design

## Visual direction

Minimal, flat, and iOS-like, with a little depth from charcoal surfaces. Dark only for v1, with an AMOLED black base (`#000000`) and near-black charcoal surfaces around `#131313`. Use off-white text and a small set of CSS variables for color, spacing, type, and control shape. Keep borders and outlines rare; use surface contrast to separate areas when it is clear enough.

Use two contrasting accents, such as the mockup’s muted lime and warm coral. Reserve them for meaningful states and actions; most text, navigation, and project grouping stays neutral. Avoid coloring every category or adding accent decoration.

## Controls

- Use compact, filled buttons. Their fill should reflect their priority: quiet charcoal for routine actions and an accent for the main action. Make controls pill-shaped, with a radius about half their height.
- Give controls more horizontal than vertical padding. Keep them visually compact without making touch targets hard to use.
- Search has a rounded outline, no fill, and a leading search icon.
- Checkboxes are circular, filled, and have a visibly thick border so they stay clear at small sizes.
- Keep navigation compact, especially the desktop sidebar. Use Phosphor icons where useful; letter placeholders in the mockup are temporary.

## Type, layout, and copy

Use the system font and plain CSS. Keep small labels readable; avoid faded all-caps labels and decorative metadata. Write concise, useful copy and favor real task, project, and time information over explanations of obvious controls.

Support desktop and mobile with layouts that adapt to their content. Screens may use different arrangements and should not be forced into a symmetric or repeated template. The mockup’s screen placement and sample content are exploratory, not settled product requirements.

Avoid glass effects, heavy borders, bulky controls, and visual decoration without a functional purpose. Do not add a component library just to achieve this style.
