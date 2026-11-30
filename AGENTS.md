# Agent instructions

## Work on a branch

Work in the main checkout; there is one task in progress at a time. Before your first edit, create a branch for the task from an up-to-date `main` (or switch to the task's existing branch) and make every change, build and commit there.

```sh
git fetch origin
git switch -c <name> origin/main
```

- Changes reach `main` through a pull request from the branch, except small fixes (see below).
- Read-only tasks (answering questions, searching, reviewing) need no branch.

## Ship through CodeRabbit

A **small fix** changes no code behaviour: README and other docs, comments, typos, formatting. Commit it and push it straight to `main` (`git push origin HEAD:main`), with no pull request or review.

Every other change is done when its pull request has passed CodeRabbit review, not when the commit lands. Once the work is committed, carry it through without waiting to be asked:

1. Push the branch, open a pull request against `main` with `gh pr create`, and comment `@coderabbitai review` on it. CodeRabbit reviews only on request, each new push included. On the free tier it allows about one review an hour, so keep one request open at a time across all pull requests: when it replies "Review rate limited", wait an hour before asking again, and never on a timer.
2. Wait for the `CodeRabbit` check to finish (`gh pr checks <n>` shows `Review completed`); a review typically takes several minutes.
3. Read every CodeRabbit finding: the unresolved review threads (`gh api graphql`, `reviewThreads` with `isResolved`) and the comments in each review body, which hold the "Outside diff range" and nitpick findings that have no thread.
4. For each finding, either fix it in a new commit or decide it is wrong. Push, then reply in its thread: `Fixed in <sha>: <what changed>`, or the reason it stands as is.
5. Comment `@coderabbitai review` again and return to step 2 for the review of the new commits.

The loop ends when the latest review raises no new findings and every CodeRabbit thread is resolved. Then report the PR link; merging stays with the user.
