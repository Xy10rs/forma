# Publish the source repository and prepare a GitHub release

This guide is for maintainers of [Xy10rs/forma](https://github.com/Xy10rs/forma). The prepared source archive contains the project, screenshots, licenses, tests and hidden `.github` configuration, without Git history or native executables. The first-repository commands below are for a new copy or fork; skip repository creation when working in the existing project.

## 1. Check the local source

Open a terminal in the prepared folder containing `Cargo.toml`. Confirm that hidden files were extracted:

```sh
ls -a
```

You should see `.github`, `.gitignore` and `rust-toolchain.toml`. Review the [current local preparation checks](GITHUB_VALIDATION.md). [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) preserves the earlier 1.0.0 release record; it is not a GitHub Actions result.

To build and verify the editor, example and distribution archives locally, use the native build dependencies described in [INSTALL.md](INSTALL.md), the pinned Rust 1.100.1 toolchain, **Python 3.11 or newer**, and `timeout`. The local Wayland fixture does not require a D-Bus session; the GitHub workflows provide one on their runners. The Python packaging and notice helpers use the standard library's `tomllib`. See [CONTRIBUTING.md](../CONTRIBUTING.md) for the maintainer environment and package command.

Run:

```sh
sh scripts/build_release.sh
```

The optional first argument selects an output directory:

```sh
sh scripts/build_release.sh ./dist
```

For version 1.0.0, the expected outputs are:

- `Forma-1.0.0-linux-x86_64.zip` and `Forma-1.0.0-linux-x86_64.zip.sha256`.
- `Forma-1.0.0-source.zip` and `Forma-1.0.0-source.zip.sha256`.

With the [native packaging tools](PACKAGES.md#rebuild-system-packages) installed, enable Debian and RPM output:

```sh
FORMA_NATIVE_PACKAGES=1 sh scripts/build_release.sh ./dist
```

This also produces `forma_1.0.0-1_amd64.deb`, `forma-1.0.0-1.x86_64.rpm` and their `.sha256` files. The AppImage and corresponding native-library source companion are built separately from a pinned library inventory; attach both before publishing a release that advertises an AppImage.

The script builds the native editor and example from source, checks the CLI and environment, runs the unit/Python/English/Russian GTK scenarios, refreshes dependency notices, and packages both archives. It has no skip-tests mode. A packaging-only source snapshot can also be created with `python3 scripts/package_source.py`; that command does not establish that a native build passed.

Generated binaries, archives, `target/` and the generated `SHA256SUMS` manifest are ignored by Git. The prepared source archive includes its checksum manifest for download verification; it does not need to become a committed source file.

## 2. Make the first local commit

Install Git and the [GitHub CLI](https://cli.github.com/) if needed. For a freshly extracted source archive:

```sh
git init -b main
git add --all
git diff --cached --stat
git ls-files .github
git commit -m "Prepare Forma 1.0.0 for GitHub"
```

`git add --all` includes the hidden `.github` files and respects `.gitignore`. If you already cloned an existing repository, keep its Git history and skip initialization.

If Git asks for an author identity, configure your own name and commit email locally, then repeat the commit. In Bash, these prompts let you enter your real values instead of copying a placeholder:

```bash
read -r -p "Commit author name: " forma_git_name
read -r -p "Commit email or your GitHub noreply address: " forma_git_email
git config --local user.name "$forma_git_name"
git config --local user.email "$forma_git_email"
git commit -m "Prepare Forma 1.0.0 for GitHub"
```

Your GitHub-provided private commit address is available in your account's email settings. No author identity is supplied by this project.

## 3. Authenticate and choose repository visibility

```sh
gh auth login --hostname github.com --git-protocol https --web
gh auth status
```

Create the repository using **one** of these commands. The account is the one authenticated above; no owner name needs to be inserted.

For a private repository:

```sh
gh repo create forma --private --source=. --remote=origin --push
```

For a public repository:

```sh
gh repo create forma --public --source=. --remote=origin --push
```

These commands create the remote, add it as `origin`, and upload the local commits. If that repository name already exists, choose the intended existing repository or another name instead of rerunning the creation command blindly.

Open the created repository:

```sh
gh repo view --web
```

The command behavior is documented in the official [authentication](https://cli.github.com/manual/gh_auth_login) and [repository creation](https://cli.github.com/manual/gh_repo_create) manuals.

## 4. Let GitHub run the checks

Open the repository's **Actions** tab. The CI workflow is configured for pushes to `main`, pull requests and manual runs. It uses Ubuntu 24.04, Rust 1.100.1, root/example formatting checks, Python tests and both interface languages in the GTK fixture. A separate job checks the editor and example with Rust 1.92.0.

Workflow files on disk do not mean CI has executed. The first hosted results become available after the workflow is pushed and allowed to run. Review failures before creating the release tag. Organization policies may require enabling the supplied Actions workflows.

For a public repository, enable private vulnerability reporting as described in [SECURITY.md](../SECURITY.md). The issue forms, pull-request template and security policy work without a hard-coded owner URL or maintainer email.

## 5. Tag the reviewed commit

The release tag must exactly match the package version with a `v` prefix. For the supplied `Cargo.toml` version 1.0.0:

```sh
git status --short
git tag -a v1.0.0 -m "Forma 1.0.0"
git push origin v1.0.0
```

Create the tag on the reviewed, committed source. Pushing it exposes that tag to the repository's audience and triggers the release workflow.

The workflow builds and checks the ZIP, DEB and RPM distributions, reads the release body from `docs/releases/v1.0.0.md`, then a separate write-enabled job creates a **draft GitHub Release** and attaches those eight package/checksum assets. For later versions, prepare a nonempty `docs/releases/<tag>.md` before tagging. It uses the repository's automatic `GITHUB_TOKEN`; the supplied workflow does not require you to add a personal access token. It does not publish the draft or overwrite an existing release. If a matching release is already public, successful verification is recorded and its existing assets are retained.

For an existing remote tag with no release yet, you can start the workflow manually:

```sh
gh workflow run release.yml --ref v1.0.0
```

The manual run must select the tag, not a branch. A tag/version mismatch is rejected. Use this as an alternative or a retry after investigating a failed run, rather than launching duplicate runs. If a draft already exists, inspect and handle it deliberately; the workflow will not replace it. Do not move a published version tag to different source.

The manual command is documented in [gh workflow run](https://cli.github.com/manual/gh_workflow_run).

## 6. Review the draft and publish when ready

Open **Releases** and inspect the draft for `v1.0.0`. Its ready-to-edit body is maintained in [docs/releases/v1.0.0.md](releases/v1.0.0.md).

Verify the version, workflow result, attached packages and checksums. Add the separately built AppImage and its matching source companion if they are listed in the release notes. Retain the prominent AI-assistance disclosure in the release body. Test downloaded packages in the intended environment and retain the documented platform limitations. Then choose **Publish release**. Until that step, it remains a draft.

The prepared binary archive and GitHub's automatically generated **Source code** downloads serve different purposes: the latter contain source, not the compiled editor. Keep the Linux binary ZIP attached as a release asset.

`.github/release.yml` groups future generated notes using pull-request labels such as `enhancement`, `bug`, `documentation` and `dependencies`; unmatched changes have a catch-all category. The first release uses the supplied written body. GitHub's [generated release notes](https://docs.github.com/en/repositories/releasing-projects-on-github/automatically-generated-release-notes) are an optional aid for later releases, not a replacement for reviewing the result.
