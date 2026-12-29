# Build rules

The owner's instructions of 27 December 2026, for every chat that builds a section. The owner may be asleep: don't ask, decide, and write the decision down.

Where another instruction file or a skill says something else, these rules win. In particular: no swarms, no Ruflo or `claude-flow` commands or agents, and no agents working side by side. The owner wants one thing at a time, so that each one can be checked.

## How the work is split

- **One chat for each section.** A chat builds one plan file from `docs/plans`, all its parts in order, and nothing from a later section.
- **Never two things at once.** One section, one chat, and one implementer at a time.
- **The coordinating chat starts the next section.** A section chat never starts another chat. It ends when its section is merged, and its last message is the debrief.
- Section 0 is the owner's own testing. Section 11 needs a school's approval. Don't build either.

## Branches

| Branch | Rule |
|---|---|
| `main` | The owner's. Never commit, push or merge to it. The owner merges `develop` into it at the end. |
| `develop` | Stands in for main. Changes arrive only through a merged pull request. |
| `feat/NN-name` | One for each section, cut from the latest `develop`: `git fetch origin`, then `git switch -c feat/01-canvas-connection origin/develop` |
| `feat/00-prove-the-risks`, `feat/01a-foundation`, `docs/prd`, `chore/remove-old-app` | Old. Everything in them is in `develop`. Leave them alone. |

- Pushing section branches and `develop`, opening pull requests into `develop`, and merging them there are approved. Always pass the base: `gh pr create --base develop`.
- Merge only when all four jobs of `.github/workflows/checks.yml` are green on the pull request: `gh pr checks --watch`. They can't run `npm run test:window`, so run that on the PC first. A red job is a finding, never something to switch off.
- Merge with `gh pr merge --merge`, so the merge commit stands for the whole section and `git revert -m 1 <merge commit>` undoes it. Then tag it `section-NN` and push the tag.
- Work in this folder, on the section's branch. No worktrees.
- Never force-push, rewrite pushed history, delete a branch or a tag, or change git config.

## Commits

- About 5 to 15 meaningful commits for a section, fixes included, each one working and with its checks passing. Never 50. So give the implementer two to four related tasks at once, with one commit and one review for the group, and put the fixes of a review in one commit.
- The last commit of a section, `feat(section-NN): complete ...`, updates the status table in `docs/PRD.md`, the build log, and any plan that turned out wrong.
- Conventional commit messages that say why. No `Co-Authored-By` line.
- The repo is public. Never commit real course data, names, grades, tokens, `.env` files or personal paths.

## How to build a section

1. Check `git status`, the branch and the log. Unknown changes are the owner's: look into them, and never discard them.
2. Use **`superpowers:subagent-driven-development`** to carry out the plan. This skill is required. The plans are finished, so don't write new ones.
3. Its scripts expect headings like `Task 01a.7`. Give them a converted copy, never the plan itself:
   ```bash
   mkdir -p .superpowers/plans
   sed -E 's/^(#+) ([0-9]{2}[a-z]?), Task ([0-9]+)/\1 Task \2.\3/' docs/plans/01-canvas-connection.plan.md > .superpowers/plans/01-canvas-connection.plan.md
   ```
   Git ignores `.superpowers/`. After a compaction, trust its ledger and `git log`.
   - The brief of a part's last task also contains what follows it. Cut it at `### Trace table`, or at the next `###` heading.
   - The base for the final review is `git merge-base origin/develop HEAD`, not `main`.
   - Where the skill leads to a question or a menu, the answer is already given: no worktree, and at the end push, open a pull request into `develop`, merge it as above, and keep the branch.
4. Test first: see the test fail, then make it pass. For a bug, find the cause before changing anything.
5. Before calling a part done, run everything in the plan's "Validation Commands" and read the output. Commands that need a real model, Canvas or a phone are not run: list them as such.
6. When a plan is wrong, fix the plan first and add a row to SHARED.md. Then build.

## The manager

- **Every task is checked by a second agent** that didn't write it, against the plan and for quality. Serious findings are fixed and checked again before the next task.
- **Every section gets one more review of the whole branch** by a fresh agent on the strongest model, before the pull request is merged. Screens also get `impeccable:impeccable-finish-reviewer`.
- Never tell a reviewer what to ignore. Findings that stay open go into the build log.

## Skills

Use any skill or command that helps, without asking. These are expected:

| When | Skill |
|---|---|
| Always | `ponytail:ponytail` at level `ultra`: the least code that fully solves it |
| Carrying out the plan | `superpowers:subagent-driven-development`, `superpowers:test-driven-development` |
| Something fails | `superpowers:systematic-debugging` |
| Any screen | `impeccable:impeccable`, with the approved DESIGN.md. Extend that look, never invent a new one. |
| Login, secrets, files or text from outside | `ecc:security-review` |
| Branches and pull requests | `ecc:git-workflow` |
| Rust code | `ecc:rust-patterns`, `ecc:rust-testing`. Reviewer: `ecc:rust-reviewer`. When a build fails: `ecc:rust-build-resolver` |
| Screens and whole-app checks | `ecc:typescript-patterns`, `ecc:react-patterns`, `ecc:e2e-testing`, `ecc:windows-desktop-e2e` |
| Before saying "done" | `superpowers:verification-before-completion` |

## Screens

- **`DESIGN.md` is approved** by the owner (27 December 2026). Screens are built with their section, from its parts and the pages in `docs/design/`. Something that isn't designed yet is made from those parts and added there ([SHARED.md](../docs/plans/SHARED.md), rule 12). The owner rejected the first look, so don't bring back anything from it.
- Extend the approved stylesheets and keep `DESIGN.md` true.
- Modern, with its own character, and useful first. No gradients, glow, glass, stat tiles or walls of cards.
- Look at every screen in a browser, light and dark, at 1376, 1280, 1100, 1000, 720, 390 and 320 px, and with long names and a full day, before calling it done.

## What needs the owner

Do safe, reversible work without asking. Some things only the owner can do, so build around them:

- **Never** use a real Canvas account or token, run the scripts in `experiments/`, install programs, change Windows settings, register startup tasks, spend money, or send messages to anyone. Write the script, test what can be tested without it, and leave running it to the owner.
- **Tools:** Rust 1.96 or newer (MSVC), Microsoft's C++ build tools, and Node 22, which only builds the web side. Check them first, as in part 01a, Task 1. If one is missing or too old, name the command for the owner and stop. Libraries come from Cargo and npm, inside the project. Nothing is installed on the PC.
- **The installer:** build it, but never run it. Never switch on "start with Windows", and run only development builds.
- **The AI model** isn't chosen. Use the plan's fake model in tests, and keep the real one switched off.
- For each row under a plan's "Needs the user", take its written default.
- **Section 0 has no results yet.** Build every task as if its tests had passed, against fakes and made-up data, even where a plan says a task waits for a result. In the debrief, name what a different result would change.
- Checks marked "by the user" stay open. Never tick them, and never invent a result.
- **A section is merged when everything a chat can check passes.** Its status in the PRD is then "Built, owner's checks open". The next section doesn't wait for those checks. Items only the owner can supply, such as DormWay's mistakes, stay open as ignored Rust tests with a reason (`#[ignore = "..."]`) and are listed.
- The private-words check needs a file only the owner can write. If it doesn't exist, use made-up data only and say that the check was not run.
- Impeccable may ask to collect usage data. Don't answer for the owner, send nothing, and go on without the step that needs it.
- Stuck after three real attempts: write down what is known, leave that piece out cleanly, and go on with what doesn't need it.
- Stop only if going on would destroy something or make every path a guess.
- If a usage limit interrupts the work, continue afterwards from the ledger.

## The debrief

At the end of a section, add an entry to [docs/BUILD-LOG.md](../docs/BUILD-LOG.md) and give the same as the last message:

1. What changed: the files by area, with everything created, modified or deleted
2. What was run, with the real results
3. What passed, what failed, and what is not verified
4. Decisions made for the owner, risks and unfinished work
5. What the owner has to do or answer
6. How to undo it

Be honest. Never claim something works without having checked it.
