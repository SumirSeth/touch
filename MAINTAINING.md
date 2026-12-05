# Maintaining Touch

How Touch's pull requests, issues and releases are handled. Contributors follow [CONTRIBUTING.md](CONTRIBUTING.md);
this file covers what happens after.

## Reviewing pull requests

- **Read the diff before you approve CI** for a first-time contributor. GitHub holds their workflows until a
  maintainer approves them.
- **CI must pass.** Nothing merges with a failing or missing check.
- **A build with the change must be tested on a real touchpad** before merging. The author's test counts if the pull
  request names the build, the laptop and touchpad model, and the Windows version. Otherwise, test it yourself.
  Touchpads report fingers differently from one model to another, so engine changes need a test on the maintainer's
  touchpad too, to make sure nothing regressed there.
- **Check the template is filled in:** why, how it was verified, what wasn't tested, `Fixes #`, and a changelog
  entry or the `skip-changelog` label.
- **Check the changelog entry's reference** before merging: the pull request number, `by @author` for contributors,
  and `fixes #` for the issue, as in `(#1, by @someone, fixes #2)`. Add or correct it yourself if it's missing.
- **Ask for changes rather than making them.** Ask the author to rebase or fix things. For small fixes, you may push
  your own commit to their branch, without rewriting theirs.

## Merging

- **Rebase and merge only**, so history stays linear and every commit message survives.
- Delete the branch after merging.
- Close the linked issue through `Fixes #` in the pull request.

## Issues

- Every bug needs steps to reproduce it, a Windows version and the laptop or touchpad model. Label it `needs-repro`
  until it has them.
- Close every issue with a reason: fixed by a pull request, won't fix, or duplicate.
- Ideas outside Touch's scope stay open with `scope: undecided` until they are planned or declined.

### Labels

| Label | For |
| --- | --- |
| `bug` | Something broken |
| `enhancement` | A new feature or an improvement |
| `performance` | Speed, memory or CPU |
| `hardware` | Specific to some touchpads or laptops |
| `documentation` | Docs only |
| `needs-repro` | A bug without steps to reproduce it yet |
| `good first issue` | Small and well understood |
| `scope: undecided` | A good idea that may not belong in Touch |
| `release` | A version bump; left out of release notes |
| `skip-changelog` | Nothing users notice; left out of release notes |

Release notes group pull requests by these labels ([`.github/release.yml`](.github/release.yml)).

## Releases

Touch uses [semantic versioning](https://semver.org). While the version is 0.x:

- **Patch** (0.1.1) for fixes only.
- **Minor** (0.2.0) for new gestures, actions or changed behavior.
- **1.0** once the config format and behavior are stable.

To release:

1. Open a release pull request that renames the `Unreleased` section of [CHANGELOG.md](CHANGELOG.md) to the version
   and date, adds a new empty `Unreleased` section, and bumps `version` in the workspace `Cargo.toml`. Label it
   `release`.
2. Merge it once CI passes.
3. Tag the merged commit on `main` and push the tag:

   ```sh
   git tag -a v0.2.0 -m "Touch v0.2.0"
   git push origin v0.2.0
   ```

4. The release workflow tests, builds and publishes the release. Its notes are the version's changelog section,
   followed by the pull requests. Installed copies find it within a day and offer **Update and restart**, which
   needs the assets `touch_X.Y.Z_x64-setup.exe` and `SHA256SUMS.txt`; don't rename them.

Never move or delete a published tag. If a release is broken, ship a patch release.

## Repository settings

Rulesets enforce these rules, and the maintainer may bypass them in an emergency:

- **`main`:** changes only through pull requests, CI must pass, no force pushes, no deletion.
- **`v*` tags:** no updates and no deletion.

Watch the repository (**Watch → All Activity**) so new issues and pull requests send notifications.

## Housekeeping

- Delete merged branches.
- Close stale pull requests after asking the author.
