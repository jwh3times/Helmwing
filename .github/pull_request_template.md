## Behavior and evidence

- Link the backlog, requirement and acceptance case. Include tests for the unsafe outcome.
- Identify sensitive output, changes to trust or freshness, and any skipped OS checks.

## Dependency review

- [ ] I reviewed the lockfile, transitive changes, licenses, advisories, maintainer history, build scripts, proc macros, native code and newly enabled features, or the graph is unchanged.
- [ ] Each direct dependency has an owner, purpose and replacement option. Updated sources match independent vendoring and the SBOM.
- [ ] An independent reviewer should compare the policy and workflow changes before accepting refreshed hashes. No automatic merge.
