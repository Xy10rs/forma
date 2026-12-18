# Prepare and publish a Forma release

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

This guide is for maintainers of [Xy10rs/forma](https://github.com/Xy10rs/forma). Its commands use **1.3.0**; use a new matching version and tag for a later release. Keep the existing repository history and published tags.

## 1. Prepare the reviewed source

Work in an existing clone, or start one:

```sh
git clone https://github.com/Xy10rs/forma.git
cd forma
```

A prepared source ZIP contains the source, documentation, licenses, tests, and hidden GitHub configuration. It has no Git history or native executable. When publishing an update to the existing repository, carry those changes into a clone rather than replacing the repository history.

Before packaging, align these inputs:

| Input | Requirement |
| --- | --- |
| Root and example Cargo manifests | Version `1.3.0`; update their own package records in the lockfiles. |
| `packaging/appimage/source_manifest.json` | Application version `1.3.0`; source coverage must match the AppImage's exact native libraries and runtime. |
| `docs/releases/v1.3.0.md` | Nonempty, accurate English release body with the AI-assistance disclosure. |
| README, package commands, changelog, and help | Describe the implemented behavior and the actual distribution filenames. |
| `docs/RELEASE_1.3.0_VALIDATION.md` | Record actual results for the candidate; historical 1.0, 1.1, and 1.2 results remain in their original documents. |

Keep the format-7 migration note: Forma 1.3 reads formats 1–6, but older editors cannot read a project saved in format 7. Verify nested layouts, hierarchy editing, events/actions, typed property bindings, independent components, cross-screen navigation, and the complete Studio project in both languages and generated applications. Retain checks for typed variables, persistent records after restart, preview/application separation, Yes/No/Error routing, Calculate A/B/Run, named connections, and earlier templates. Application data is separate from project definitions and must never enter a source or binary archive.

## 2. Build, check, and package

Use the [maintainer environment](../CONTRIBUTING.md#development-environment): the pinned Rust **1.100.1** toolchain, native development libraries, **Python 3.11 or newer**, and `timeout`. Native package tools are described in [PACKAGES.md](PACKAGES.md#rebuild-system-packages).

```sh
FORMA_NATIVE_PACKAGES=1 sh scripts/build_release.sh dist
```

The script builds the editor and tracked example, checks formatting, runs Rust/Python and English/Russian GUI/export scenarios, refreshes dependency notices, and creates the distributions. It has no skip-tests mode. To build only the binary and source ZIPs, omit `FORMA_NATIVE_PACKAGES=1`.

The local Wayland fixture does not require a D-Bus session. GitHub's runners supply one. Keep actual environment limitations in the validation record.

Expected outputs:

- `Forma-1.3.0-linux-x86_64.zip` and its `.sha256`.
- `Forma-1.3.0-source.zip` and its `.sha256`.
- `forma_1.3.0-1_amd64.deb` and its `.sha256`.
- `forma-1.3.0-1.x86_64.rpm` and its `.sha256`.

Build the **AppImage** and **AppImage source companion** separately using [the pinned packaging instructions](PACKAGES.md#rebuild-the-appimage). The resulting `Forma-1.3.0-x86_64.AppImage` and `Forma-1.3.0-AppImage-sources.tar.xz` each have a checksum sidecar. Attach both files when offering the AppImage.

A populated source cache can be reused with `--offline`, provided the library inventory still matches. Regenerate the versioned source companion from the new bundle manifest; renaming an old archive does not update its contents. Use a consistent `SOURCE_DATE_EPOCH` for a deliberate reproducible packaging run, and keep the source manifest's timestamp consistent with that choice.

Verify the distributions from their output directory:

```sh
cd dist
sha256sum --check *.sha256
cd ..
```

The source packager excludes binaries and caches. `python3 scripts/package_source.py` creates a source snapshot without a build; running that command alone does not establish that the application passed its checks.

## 3. Commit and review hosted CI

Review exactly what will be uploaded:

```sh
git status --short
git add --all
git diff --cached --stat
git diff --cached
git ls-files .github
git commit -m "Prepare Forma 1.3.0"
git push origin main
```

Use the appropriate feature branch and review process when collaborating. `git add --all` respects `.gitignore`, including exclusions for binaries, `target/`, archives, and generated checksum manifests. Configure your own commit name and email if Git requests them; the source archive does not supply an author identity.

Open the [Actions page](https://github.com/Xy10rs/forma/actions). CI runs on `main` pushes and pull requests. It checks formatting, Python helpers, Rust, both UI languages, generated applications, the tracked example, dependency notices, and the Rust **1.92.0** minimum supported version. Wait for the reviewed source commit's results; the presence of workflow files is not evidence of a completed run.

If using the GitHub CLI, authenticate with your existing account through `gh auth login --hostname github.com --git-protocol https --web`. [GitHub's authentication manual](https://cli.github.com/manual/gh_auth_login) describes that flow. A connector can upload the same reviewed source; verify the resulting commit and tree before tagging it.

## 4. Tag the reviewed commit

The tag must equal the Cargo version with a `v` prefix:

```sh
git status --short
git tag -a v1.3.0 -m "Forma 1.3.0"
git push origin v1.3.0
```

The **Draft release** workflow accepts tag refs only. It checks the tag against `Cargo.toml`, requires `docs/releases/v1.3.0.md`, builds and verifies ZIP/DEB/RPM assets, and creates a draft with those eight package/checksum files. It uses the automatic `GITHUB_TOKEN`; no separate personal access token is required by the workflow.

For an existing tag with no release yet, a manual run is available after investigating any previous failure:

```sh
gh workflow run release.yml --ref v1.3.0
```

Select the tag rather than `main`. The workflow refuses a tag/version mismatch. It does not replace an existing draft. If the matching release is already public, the build and verification still run, and the final step keeps the existing published assets. Do not move a published tag to another commit.

See [gh workflow run](https://cli.github.com/manual/gh_workflow_run) for the CLI command.

## 5. Complete the draft and publish

Open **Releases** and the `v1.3.0` draft. Review its body against [the maintained release notes](releases/v1.3.0.md), preserve the prominent AI disclosure, and add the separately verified AppImage and source companion with their checksum files. A full release has **six distribution files and six checksum sidecars**.

Check the tag's exact commit, workflow conclusions, downloaded filenames, sizes, checksums, package metadata, and the stated compatibility limits. Keep the validation record factual: extraction and startup are distinct from a complete target-system installation; a headless GTK fixture does not cover every desktop service or physical device.

Choose **Publish release** only when the candidate and attached files are ready. Verify that the release is public, that the listed files download, and that the published tag still points to the reviewed commit. GitHub's automatically generated **Source code** archives require compilation; keep the prebuilt Linux distributions attached separately.

For another version, create new assets and a new tag. Historical validation records and prior release notes remain unchanged.
