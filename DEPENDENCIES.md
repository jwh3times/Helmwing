# Rust dependency and release controls

The product has six direct external declarations, including Unix-only libc. The lockfile contains 28 external packages across targets and optional paths. The [CycloneDX 1.6 SBOM](security/helmwing.cdx.json) describes the resolved Cargo graph with package URLs, licenses, archive digests and relationships. It is a source inventory. It does not claim that every package is linked into each executable. Git, OS libraries, the Rust toolchain, project test adapters and development utilities are separate prerequisites.

## Enforced locally

| Control | Implementation |
|---|---|
| Version resolution | Rust 1.101.0 in rust-toolchain.toml. Cargo.lock supplies exact dependency selections. Build and test with --frozen. |
| Direct dependencies | [Approved declarations](security/approved.json) bind the target, dependency type, version range and features to a purpose, role and alternative. The CLI maintainer role is proposed until a person is assigned. |
| Offline continuity | .cargo/config.toml points at vendor. The offline policy script checks every vendored file and package checksum, rejects unexpected entries and verifies [reviewed hashes](security/reviewed.json). Archive internal mirrors and the compiler separately for long-term recovery. |
| Sources and licenses | deny.toml rejects unapproved registries, Git sources, duplicate versions and wildcards. The allowed licenses are MIT, Apache-2.0 and Unicode-3.0. Dual-licensed dependencies may satisfy the policy through one permitted option. [Notices](notices/crate-licenses.txt) point to shipped source licenses. |
| Advisories and health | RustSec warnings fail the audit. The registry check flags yanked versions, inconsistent archive digests, incomplete data and direct packages with no stable release in a year. This last threshold triggers review and can also flag mature, stable libraries. |
| Release integrity | A detached OpenSSL signature covers the full checksum manifest, including both executables, source, vendor tree, SBOM and build declaration in security/provenance.json. |

## Run the gates

Run `python3 -B tools/policy.py` and `cargo deny --frozen check licenses bans sources` locally. The policy checker requires only Python 3.11+, Cargo and the pinned Rust compiler. Install review tools outside the source tree with `cargo install --locked cargo-audit --version 0.23.0` and `cargo install --locked cargo-deny --version 0.22.3`. The following checks require current network access or separately managed mirrors.

~~~sh
cargo audit --deny warnings
cargo deny --locked check advisories licenses sources bans
python3 -B tools/health.py
~~~

[CI](.github/workflows/ci.yml) runs builds and tests on Windows and Linux, compares a fresh vendor reconstruction against the submitted tree, and runs security checks for pushes, pull requests and a weekly schedule. [Dependabot](.github/dependabot.yml) proposes Cargo, Actions and Python tool updates. These files take effect only when installed in a repository with the services enabled. No repository, protected branch or automated merge setting was changed. Configure required checks and independent approval for workflow, policy, lock and vendored changes.

## Updating a crate

1. Start from a clean review branch. Review upstream ownership, releases, open advisories, features, license changes, build scripts, procedural macros and unsafe code. Document why the update is needed. Refresh the applicable approval entry when changing a direct declaration.
2. In a disposable development checkout, temporarily move .cargo/config.toml outside the checkout so Cargo can resolve new packages. Run `cargo update -p NAME --precise VERSION` or a narrowly scoped manifest change. Run `cargo vendor --locked vendor` and restore the reviewed configuration even if resolution fails. Never modify vendored sources by hand.
3. Review `cargo tree --frozen -e features` and the lockfile diff. Prepare the new records with `python3 -B tools/policy.py --refresh`. This writes review material. It conveys no independent approval. A bot-generated lockfile update will need the matching vendor and inventory refresh.
4. Rerun offline and online checks, both target builds and the verification suite. Require an independent diff review. If an advisory has no fix, identify exposure, disable the affected path, replace the crate or maintain a reviewed internal fork under an explicit source-policy change. Record an owner and expiry for any exception. The supplied configuration contains no ignored advisory IDs.

## Verify a pristine extraction

~~~sh
python3 -B tools/sign.py --verify security/signer.pem
~~~

OpenSSL and Python are required for signature verification. The supplied public key belongs to a disposable local test keypair. A bundled public key on its own cannot establish publisher identity. Compare its SHA-256 fingerprint against an independent trusted value before relying on it. The script checks the file list and bytes, excluding build output, Git metadata and Python caches. Extract into a clean folder. Rebuilding, adding a demo workspace under the extraction root or editing docs may invalidate the original manifest.

For a controlled release, stage both builds using the declared commands, replace the local signing procedure with an organization-controlled signing environment and distribute the trusted public key through an independent channel. The included helper accepts `python3 -B tools/sign.py --sign /external/private.pem --label "controlled builder"` for a compatible file-based key. Keep private keys outside the release tree. The local statement uses an in-toto envelope and a custom predicate. No hosted build attestation, Authenticode signature or independent provenance certification is claimed.

## Increment C review

The product version changed to 0.3.0-c. The six direct declarations, all 28 external package versions, vendored sources and allowed licenses are unchanged from B. The lockfile and reviewed hashes now cover the C package. The registry inventory is retained for this unchanged graph. The RustSec snapshot scan, license, source and ban checks were rerun locally. Hosted checks still require repository configuration.

## Increment D review

The application version is 0.4.0-d. Only the Helmwing package version changed in the manifest and lockfile. The six direct declarations, 28 external packages, license notices and vendored source are unchanged. The reviewed file hashes and CycloneDX application record were regenerated with `python3 -B tools/policy.py --refresh` and verified in ordinary check mode. D uses the existing Rust libraries and Python standard library. The trust token uses the package version at compile time. Reauthorize any unattended selections after upgrading.

## Increment E review

0.5.0-e adds a Rust library target in the existing package. The direct declarations, third-party lock entries, licenses and vendored files are unchanged. The release version and package metadata changed. Regenerate the inventory and CycloneDX with tools/policy.py --refresh and verify with the regular policy check. Local packages are unsigned. Require independent review of source, executable and release provenance before distribution.
