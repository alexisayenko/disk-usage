# Tasks

The history of the work: one file per task, `task-XXXX.md`. A new task takes the
next number after the highest one. Numbers are never used again.

## When to write one

Write a task before a feature, a fix or any larger change. Typos and small
tweaks do not need one.

## Format

```markdown
---
task_id: task-0001
title: Short sentence that starts with a verb, no full stop
status: done
done_date: 2026-01-15
---

# Same title

What was done and why. Decisions and reasons that the code and the commit
message do not show.
```

- `status` is `to do`, `in progress`, `blocked`, `done` or `cancelled`. For a
  cancelled or blocked task, the text says why.
- `done_date` is the day the task was done.
- `parent_task` (optional) is the task that this one continues.
- `target` (optional) is `release-N`, the release that the task belongs to,
  counted from the first public release.

## Rules

- Change the task file in the same commit as the work it describes.
- Do not delete finished or cancelled tasks.
- Finished tasks are history. They describe the app as it was then, so do not
  update them when the app changes.
