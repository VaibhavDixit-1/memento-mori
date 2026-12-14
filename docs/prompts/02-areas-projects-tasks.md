# Plan 02 implementation prompt (draft)

> This prompt is provisional until the user answers U1–U12 in `02-areas-projects-tasks.md` and that plan is finalized. Do not start implementation from this draft prompt before then.

```text
Continue Memento Mori from the finalized Plan 02 on main.

Read AGENTS.md and the finalized docs/plans/02-areas-projects-tasks.md first. Treat older docs as working notes unless the finalized plan explicitly confirms a decision. The plan records the user's approved entity relationships, file fields, lifecycle behavior, list/navigation scope, and safeguards; follow those decisions instead of reviving unresolved older assumptions.

Before editing, check git status and branch state. Create feat/02-areas-projects-tasks from current main. Implement Plan 02 as cohesive, reviewable slices. Keep the local-first synced folder as source of truth, preserve unknown YAML fields and Markdown bodies, keep Rust responsible for record/file operations, use typed Tauri helpers, and follow the Svelte 5 runes-only rules in AGENTS.md.

Do not expand into repeat rules, reminders, calendar, or time tracking unless the finalized Plan 02 explicitly includes them. Keep the appearance controls small and avoid generic marketing/reassurance copy. Update docs and CHANGELOG when implementation changes confirmed behavior. Run the verify skill before reporting done, and report Linux/Android device testing distinctly from automated checks.

Begin by auditing the current core storage/index APIs against the finalized plan, then implement the first complete vertical slice. Do not ask the user to repeat decisions already recorded in the finalized plan. Ask only if implementation reveals a genuine conflict or a new product decision that cannot be resolved from confirmed instructions.
```
