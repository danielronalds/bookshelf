---
name: cleanup-merged-branches
description: Find and clean up Bookshelf worktrees and Git branches whose work has landed in main. Use for audits or removal of merged worktrees, branches on origin, or local branches.
---

# Clean up merged branches

## Identify candidates

1. Confirm that `origin` points to the Bookshelf GitHub repository and fetch `origin/main`. Use the fresh remote main for ancestry checks because the local checkout can be behind.
2. Run `git worktree list --porcelain` for linked worktrees, `git ls-remote --heads origin` for live remote branches, and `git for-each-ref refs/heads` for local branches. Record each candidate's full ref and tip commit. Protect `main` and the primary checkout.
3. For remote branches, verify that the branch is the head of a merged PR from this repository into `main`. Match the live tip to the PR's head commit and confirm that the PR's merge commit is reachable from `origin/main`. Check for open PRs using the branch as a head or base and keep branches still in use.
4. For a local branch or its worktree, check the local tip independently. It qualifies if its tip is reachable from `origin/main` or matches the verified head of its merged PR. The latter covers squash and rebase merges. A matching branch name alone cannot establish that the branch has no newer commits.

Use the available PR tools to verify the source repository and both commits. With GitHub CLI, `gh pr list --repo OWNER/REPO --state merged --base main --head BRANCH --json number,url,headRefName,headRefOid,isCrossRepository,mergeCommit` also finds merged PRs after their source branches have been deleted. Inspect all matching results if the branch name has been reused.

## Apply the requested cleanup

For inventory requests, stop after identifying and reporting candidates. Remove worktrees, remote branches, and local branches only when the user requests the corresponding cleanup. Recheck tips before deletion and skip any ref that has moved.

1. **Worktrees.** Inspect each candidate with `git -C PATH status --porcelain=v1 --untracked-files=all --ignored=matching`. Keep detached or locked worktrees, worktrees with an in-progress Git operation, and worktrees with changes or local files. Recognised generated output such as Cargo's `target/` can be discarded. Use `git worktree remove PATH` without force so Git can reject an unsafe removal.
2. **Remote branches.** Re-read the live refs immediately before deletion. Pass the verified branch refs explicitly to `git push --atomic origin --delete REF...`. If the push fails, refresh the refs and report any blocked deletions.
3. **Local branches.** Recheck that each branch is free of worktree checkouts. Try `git branch -d -- BRANCH` on each verified branch. If Git rejects it because of a squash or rebase merge or a stale local comparison target, use `git branch -D -- BRANCH` only after rechecking the exact tip against the merge evidence.

Verify removals using the worktree list, live remote heads, and local refs as applicable. Report what was removed with the matching PR links where available, plus any candidates kept and the reason.
