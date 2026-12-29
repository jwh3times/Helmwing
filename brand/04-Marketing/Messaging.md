# Helmwing

**Tagline** — Many paths. One outcome.

**Category** — Multi-repository development with AI coding agents.

**One line** — Coordinate AI coding agents across repositories and verify their changes against one spec.

**Short description** — Helmwing gives engineering teams one place to plan a change across repositories, coordinate coding agents and review the combined result. Each repository keeps its own workflow. Reviewers can trace each decision back to the original requirement.

## Launch post

A requester can’t approve their own transfer. The web app hides the button. The API still accepts the request.

Which pull request shows you the whole problem?

We're building Helmwing for changes like this. Start with one spec, map the repositories it affects, then review each agent’s work against the same acceptance criteria.

What rule has slipped through the gaps between your repositories?

helmwing.com

## Short social post

Four repositories. One approval rule. The UI enforces it, but the API lets it through. Helmwing brings the checks into one review so teams can see where the changes disagree. helmwing.com

## Email introduction

**Subject** — How do you review a feature across four repositories?

Hi,

When a feature touches a web app, an API, a shared contract and an event stream, who checks that all four agree?

We're building Helmwing to help engineering teams coordinate coding agents across those repositories. A reviewer can start with the requirement and see where each implementation satisfies it or needs attention.

Would you have 20 minutes to walk through a transfer approval example and compare it with your team's process?

## GitHub introduction

# Helmwing

Many paths. One outcome.

Plan one change across repositories, assign work to coding agents, and review the implementation against a shared spec.

## Demo narrative

1. Open the website and introduce the rule that a requester cannot approve a transfer.
2. Open the demo. Filter for Review and inspect transfers-api.
3. Review the proposed fix. Show how an API test with identical requester and approver IDs should return HTTP 403.
4. Restore all checks and compare the web app result. The example stays paused until the API passes verification.

## Editorial guardrails

Use Helmwing as one word. Lead with cross-repository development in first mentions. Use concrete verbs like plan, coordinate and verify. Reserve “Autonomy with direction.” for internal positioning. Treat all interface examples as concepts. Confirm release scope and URLs before distributing copy. Avoid unverified metrics, customer names, security assurances and claims of guaranteed correctness.
