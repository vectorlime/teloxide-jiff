---
name: release
description: Cut a fork release - run the checks, finalize CHANGELOG_FORK.md and create a jiff-N git tag. The tag and the push happen only after the owner confirms.
---

# release

Releases are git tags `jiff-N` on `main` (`jiff-1`, `jiff-2`, ...). Nothing is
published to crates.io: all crates are `publish = false`, crate versions stay
as upstream has them.

## Steps

1. `git status` is clean and the branch is `main`.
2. Run the `check` skill. Stop if anything fails or adds a new warning.
3. Find the next number: `git tag --list 'jiff-*' --sort=-v:refname | head -1`.
4. In `CHANGELOG_FORK.md` rename `## unreleased` to
   `## jiff-N - YYYY-MM-DD`, keep the "Based on upstream `<hash>`" line, and add
   a fresh empty `## unreleased` above it.
5. Make sure `MIGRATION.md` describes every breaking change in this release
   and that the `tag = "jiff-N"` example in `README.md` names the new tag.
6. Show the owner: the changelog section, the `git diff --stat` since the
   previous tag, and the check results. **Wait for confirmation.**
7. Only after confirmation, and only the steps the owner approved:
   - commit: `chore(release): jiff-N`
   - `git tag -a jiff-N -m "teloxide-jiff jiff-N"`
   - `git push origin main` and `git push origin jiff-N`

Never push to `upstream`. Never move or delete a published tag.
