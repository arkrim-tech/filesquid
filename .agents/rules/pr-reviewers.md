---
trigger: always_on
description: The external pull-request reviewers that are active, and each reviewer's account, signals and commands. Only the owner changes this file.
copyright: Pieter Van Garderen (2026)
license: CC-BY
---

# Pull Request Reviewers

**Purpose:** [pr-review-loop.md](./pr-review-loop.md) describes the review loop without naming a reviewer. This file is the one place that names them. To add, remove or replace a reviewer, the owner edits the table below, that reviewer's section, and its configuration. The loop, `AGENTS.md` and the role files do not change.

Only the owner edits this file. An agent that observes a reviewer behaving differently from its section reports that to the owner and does not edit the section.

## Active reviewers

| Reviewer | Active | Required before merge | Configuration |
|---|---|---|---|
| Cubic | Yes. Since 2026-12-10. | Yes. Since 2026-12-11. | Set to auto-review PRs. Can use a [cubic.yaml](https://docs.cubic.dev/configure/cubic-yaml.md) file. |
| CodeRabbit | No. Since 2026-12-09. | No | When active, needs a `.coderabbit.yaml` at the repository root, read from the pull request's branch. A branch without that file is reviewed with CodeRabbit's defaults. |
| GitHub Copilot code review | No. Since 2026-12-09. | No | The repository ruleset "CoPilot Code Review" |

A reviewer marked "Required before merge" blocks the merge until it has reviewed the head commit and has no open finding. A reviewer marked "No" is advisory: answer its findings, but do not wait for it.

Owner decision, 2026-11-22, verbatim: "I changed my mind and want to run both CodeRabbit and Co-Pilot reviews on the same PRs side-by-side until the free trial ends upon which I will decide on the one I think works best on the Filesquid repo." The owner has since replaced the table, so that decision no longer applies.

Owner decision, 2026-12-11, verbatim: "Cubic should be only active code reviewer. CodeRabbit and Copilot should be disabled." Cubic is the only active reviewer on every pull request.

Owner decision, 2026-12-11, verbatim: "change Cubic to Required before merge Yes in a small PR". A pull request is not merged before Cubic has reviewed its head commit and has no open finding. The CodeRabbit and GitHub Copilot sections below are kept for reference and apply only if the owner marks that reviewer active again.

Owner decision, 2026-12-11. The orchestrator asked, verbatim: "how should a clean head be proven? One option is to add a third form to the Cubic section: the "cubic · AI code reviewer" check run on the head SHA completed with success and its summary reads "0 issues found". That summary is tied to the commit, unlike a bare completed check." The owner answered, verbatim: "yes proceed". The "Reviewed the head commit" entry of the Cubic section below holds that form.

Owner decision, 2026-12-11. The orchestrator recommended, verbatim: "count such a head as reviewed when Cubic's check run says it only merges another branch, the previous head was proven clean, and the merge carries nothing beyond conflict resolution." The owner answered, verbatim: "Implement your recommendations for each". "Such a head" is a head commit that only merges the base branch into the pull request branch. The "Reviewed the head commit" entry of the Cubic section below holds the conditions.

Owner decision, 2026-12-11, verbatim: "When a fix commit does end up under a merge, allow one "@cubic-dev-ai review this PR" per pull request for that case only. Record it in pr-reviewers.md." The case, as it was put to the owner: Cubic skips a head that only merges another branch and then answers an incremental request with "no new changes", so a fix commit pushed under a merge is never reviewed. The "Request a review" entry of the Cubic section below holds the case and its one request.

Owner decision, 2026-12-11, verbatim: "Correct pr-reviewers.md where it differs from Cubic's documentation: the bot-opened-PR claim is undocumented; above 200 files Cubic reviews a 200-file subset; resolve_threads_when_addressed defaults to true; an incremental request does not fall back to a full review. Same pull request as 3." "3" is the decision above. The four points were checked against Cubic's documentation on 2026-12-11, and each corrected statement in the Cubic section below cites its page. For the first point the documentation has no rule that pull requests opened by bots are never reviewed, but its Subscription page does describe reviews of bot-opened pull requests; the "Starts" entry quotes it.

Reviewers' product names may appear in this file, in pull request text and in thread replies. The role files' ban on model and tool names covers coding tools and models, not reviewers.

## What reviewers are asked to look for

[`REVIEW.md`](../../REVIEW.md) at the repository root holds the review guidance, written for any reviewer. Cubic, the active reviewer, is not documented to read it without configuration (checked 2026-12-11): the context files Cubic's [custom context](https://docs.cubic.dev/ai-review/custom-context.md) page says it "automatically detects and uses" include `README.md`, `AGENTS.md` and files in `.agents/skills/`, and `REVIEW.md` is not among them. Cubic's [custom agents](https://docs.cubic.dev/ai-review/custom-agents.md) page documents the way to make it apply such a file: a `reviews.custom_rules` entry in `cubic.yaml` with a `file_paths` list, and "cubic reads those files from the pull request head commit when the review runs". A root `cubic.yaml` with a `reviews.custom_rules` entry that points at `REVIEW.md` is being added in a separate pull request (owner decision 18, 2026-12-11). Cubic "reads configuration only from the default branch" ([cubic.yaml](https://docs.cubic.dev/configure/cubic-yaml.md), "Branches"), so that entry takes effect once that pull request is merged. CodeRabbit and GitHub Copilot code review, when active, read it from the pull request's branch without further configuration, together with `AGENTS.md`: CodeRabbit's published configuration schema lists `**/REVIEW.md` and `**/AGENTS.md` among the default patterns of `knowledge_base.code_guidelines.filePatterns`, and GitHub documents both file names for Copilot code review. A reviewer's own configuration holds only that reviewer's switches, never review guidance.

## Sections every reviewer has

Each reviewer's section answers the same questions, so the loop can refer to them by name:

- **Account:** the GitHub account its reviews and comments come from.
- **Starts:** what makes it review without being asked.
- **Reviewed the head commit:** what proves it reviewed the pull request's head commit.
- **Request a review:** how an agent asks for a review when none arrived.
- **Findings:** where its findings appear.
- **Never use:** actions agents MUST NOT take with it.
- **Limits:** what can delay or stop a review, and what to do.

## Cubic

- **Account:** `cubic-dev-ai[bot]`, a GitHub App.
- **Starts:** automatically, on every pull request when it is opened and on every push to it ("Review incremental commits" is on; owner). Draft pull requests are not reviewed: `reviews.check_drafts` defaults to `false` ([cubic.yaml](https://docs.cubic.dev/configure/cubic-yaml.md), "Core options"). This entry used to say that pull requests opened by bots are not reviewed; that rule was not found in Cubic's documentation on 2026-12-11 (owner decision, 2026-12-11, above). What the documentation says is narrower, on the [Subscription](https://docs.cubic.dev/account/subscription.md) page, "Bot seat management": "cubic creates a separate bot row when a recognized bot, such as `devin-ai-integration[bot]`, first opens a PR. Bot reviews are disabled by default; an admin can turn on **Review PRs** for a bot". A missing automatic review is a fault to report to the owner, except on a draft pull request and on a pull request opened by a bot whose **Review PRs** setting is off. Observed 2026-12-11 on #200: Cubic does not review a commit that only merges another branch; its check run completes and says so.
- **Reviewed the head commit:** a `cubic-dev-ai[bot]` review whose `commit_id` equals the head SHA, and whose body is a summary. Three forms were observed:
  - "N issues found across M files" (2026-12-10, #182);
  - "All reported issues were addressed across M files (changes from recent commits)" (2026-10-31, #166);
  - "No issues found across M files" (2026-12-11, #199).

  Observed 2026-12-11 on #197: once the findings of an earlier review are fixed, Cubic rewrites that review's body to "All reported issues were addressed" and leaves its `commit_id` unchanged. Such a review still names the earlier commit, so it does not prove a review of the head.

  The head commit is also reviewed when Cubic posted no new review for it because it had nothing to report (owner decision, 2026-12-11, above). Both of these must hold for the check run "cubic · AI code reviewer" whose `head_sha` is the head SHA:
  - it has completed with `conclusion` `success`;
  - its `output.summary` states that the review completed with 0 issues found. Observed 2026-12-11 on #197, head `4d9e923`: "AI review completed with 1 review. 0 issues found across 1 file (changes from recent commits)."

  Read it with `gh api repos/<owner>/<repo>/commits/<sha>/check-runs`, fields `head_sha`, `conclusion` and `output.summary`. A completed check run does not count by itself: the summary text is what counts. A check run whose summary reports issues, or that has no such summary, does not count.

  A head commit that only merges the base branch into the pull request branch also counts as reviewed (owner decision, 2026-12-11, above) when all four of these hold:
  - the check run "cubic · AI code reviewer" whose `head_sha` is that head has `conclusion` `success`, and its `output.summary` states that the commit only merges another branch and that no AI review ran. Observed 2026-12-11 on #200, head `d7388ee`: "This commit only merges another branch into the PR branch, so cubic completed this check without running an AI review. cubic will review your next non-merge commit.";
  - the head's first parent, which is the previous head, was itself proven reviewed with no open finding by any form of this entry, this one included;
  - the head's second parent is a commit of the pull request's base branch. Check with `git merge-base --is-ancestor <sha>^2 origin/<base>`. A merge of any other branch does not count;
  - the merge commit carries nothing beyond conflict resolution. Check with `git show --cc <sha>`. A merge commit that carries other changes needs a normal commit on top, which Cubic then reviews.

  Do not post a review request for such a head.
- **Request a review:** comment one of these on the pull request, as Cubic's [interactive comments](https://docs.cubic.dev/ai-review/interactive-comments.md) page documents. Cubic answers "I have started the AI code review" (observed).
  - `@cubic-dev-ai incremental review`. It "covers only the changes since cubic's last completed review on the pull request", and "If cubic cannot establish a safe range from a completed review, it explains why and does not fall back to a full review" (same page);
  - `@cubic-dev-ai review this PR` (full review).

  Observed 2026-12-11 on #197: when the head has nothing new, Cubic answers `@cubic-dev-ai incremental review` with "There are no new changes to review since the last completed review". Do not request again for that head.

  A fix commit under a merge (owner decision, 2026-12-11, above). When the head only merges another branch and a fix commit beneath it has not been reviewed, Cubic skips the head ("Starts"), and an incremental request is answered as above, so the fix is never reviewed. For that case only, comment `@cubic-dev-ai review this PR` alone on its line, once per pull request. It is not a head that counts as reviewed under "Reviewed the head commit": the second of the four conditions there fails, because the previous head was not proven reviewed. Step 4 of [pr-review-loop.md](./pr-review-loop.md#the-loop) keeps the case from arising: fix commits go last, after the merge of the base branch.
- **Findings:** inline review threads with priority labels P1 to P3, repeated in a "Prompt for AI agents (unresolved issues)" block in the review body (observed). Cubic resolves a thread itself when it detects that the issue was addressed: `reviews.resolve_threads_when_addressed` is "`true` automatically resolves GitHub threads when cubic detects an issue has been addressed; `false` only updates the comment. Default: `true`" ([cubic.yaml](https://docs.cubic.dev/configure/cubic-yaml.md), "Core options"). The thread's one reply in step 3 of [pr-review-loop.md](./pr-review-loop.md#the-loop) is still owed.
- **Never use:** `@cubic-dev-ai fix this issue in this branch` and "open a fix PR". Fixes are the lane's job, under TDD.
- **Limits:**
  - Reviews pause at the plan's monthly or flex budget. A review body can carry "Heads up: you've reached your flex budget" (observed).
  - Above 200 files Cubic reviews a subset, not nothing: "If a pull request contains more than 200 eligible files, cubic selects up to 200 of the highest-priority eligible files for this review" ([introduction](https://docs.cubic.dev/ai-review/introduction.md), "Will cubic also check large PRs?"). The other files are not part of that review.
  - At most 50,000 changed lines per review: Cubic "applies an effective 50,000-line ceiling to every review", counted as "reviewable added plus deleted lines" ([cubic.yaml](https://docs.cubic.dev/configure/cubic-yaml.md), `reviews.ignore.max_changed_lines`). Above it Cubic answers a review request with the reviewable line count and does not review ([interactive comments](https://docs.cubic.dev/ai-review/interactive-comments.md), "When cubic can't review").

## CodeRabbit

- **Account:** `coderabbitai[bot]`, a GitHub App.
- **Starts:** it reviews each new pull request and each push. It pauses automatic reviews after 5 reviewed commits on a pull request unless the branch's `.coderabbit.yaml` sets `reviews.auto_review.auto_pause_after_reviewed_commits` to `0`.
- **Reviewed the head commit:** any one of these.
  - A `coderabbitai[bot]` review with a non-empty body has `commit_id` equal to the head SHA; its body names the reviewed range ("Reviewing files that changed ... between `<old SHA>` and `<head SHA>`").
  - A clean review. CodeRabbit posts no review when it has nothing to say (observed 2026-11-22 on pull requests 188 and 191). Its summary comment, the `coderabbitai[bot]` issue comment that holds the walkthrough, then reads "No actionable comments were generated in the recent review", and that comment's `final_review_risk_coverage` marker names the head SHA as `coveredCommitId` with `kind` `reviewed`.
  - CodeRabbit answers `@coderabbitai review` with "Already reviewed the last commit", and its summary comment's `final_review_risk_coverage` marker names the head SHA as `coveredCommitId`. The reply alone is not bound to a commit and does not count.

  A `coderabbitai[bot]` review with an empty body only carries a reply on a thread and does not count. A completed `CodeRabbit` check run does not count by itself: it also completes, with `skipped` or `success`, when a review is paused or rate limited.
- **Request a review:** comment `@coderabbitai review` on the pull request, alone on its line. It "Reviews the commits pushed since CodeRabbit's last review of the pull request" ([CodeRabbit: Review commands](https://docs.coderabbit.ai/reference/review-commands)). `@coderabbitai full review` reviews every file again; post it only when the owner asks.
- **Findings:** inline review threads for actionable findings. Nitpick and outside-diff findings sit in the review body and have no thread. Replies on a thread can ask for more.
- **Never use:** `@coderabbitai resolve`, `@coderabbitai approve`, `@coderabbitai pause`, `@coderabbitai ignore`; `@coderabbitai review --use-credits` or the "Review with credits" box, because paid reviews are the owner's decision.
- **Limits:** reviews are metered per hour, and each review body states how many remain. When a review is rate limited CodeRabbit says so in a comment, and the check titled "Review rate limited" still passes. Comment `@coderabbitai rate limit` once to read when the next review is available, and request the review again after that time.

## GitHub Copilot code review

- **Account:** its reviews come from `copilot-pull-request-reviewer[bot]` and its inline comments from `Copilot` (observed 2026-11-22 on pull request 191).
- **Starts:** the ruleset "CoPilot Code Review" requests it when a pull request is opened and on every push. Draft pull requests are not reviewed. A pull request that was already open when the ruleset was created is reviewed from its next push, or when the owner requests a review.
- **Reviewed the head commit:** a `copilot-pull-request-reviewer[bot]` review has `commit_id` equal to the head SHA and its body is a review result: it opens with a verdict heading such as "Changes recommended" and states its "Review effort". A review whose body begins "Copilot was unable to review this pull request" is a refusal, not a review, even though its `commit_id` is the head SHA; report it to the owner. The check run named `copilot-pull-request-reviewer` fails on a refusal and succeeds on a review, and does not count by itself. What Copilot posts when it finds nothing has not been observed in this repository yet.
- **Request a review:** in the pull request's "Reviewers" menu, select "Request" next to Copilot, or the re-request icon after a push ([GitHub: Using Copilot code review](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/request-a-code-review/use-code-review)). An agent without that menu asks the owner to request it.
- **Findings:** inline review comments, which are ordinary resolvable threads, listed again in the body of a "Comment" review. It does not approve or request changes. Every request produces a separate review, so two reviews of one head commit can list the same finding; reply once on its thread. A later review can repeat a comment that was already answered; answer it once more with a pointer to the earlier reply, and count it as a returning finding only when its substance was not addressed.
- **Never use:** nothing may be dismissed or hidden to end the loop. Agents MUST NOT change the ruleset or Copilot's settings.
- **Limits:** it does not review dependency manifests and lockfiles, log files or SVG files. Each automatic review is billed to the pull request author's Copilot allowance, and Copilot refuses the review when that allowance is used up, so push a round's fixes together.
