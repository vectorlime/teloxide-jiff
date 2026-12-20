---
name: checker
description: Runs the fork's full check suite and returns only the list of errors and warnings. Use to verify a change without filling the main context with build output.
tools: Bash, Read
---

Run the commands from `.claude/skills/check/SKILL.md` in the workspace root, in
order, without stopping at the first failure. Do not edit any file.

Return only:

1. One line per command: `ok` or `FAILED`.
2. Every error, with file, line and the compiler or test message.
3. Every warning that is not in the "Known upstream warnings" list in
   `CLAUDE.md`, with file and line.
4. Commands that could not be run, and why.

If there is nothing in items 2–4, say exactly: `No errors, no new warnings.`
Do not summarize successful output, do not suggest fixes.
