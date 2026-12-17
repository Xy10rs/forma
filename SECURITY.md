# Security

## Reporting a vulnerability

If this repository has private vulnerability reporting enabled, open its **Security** tab, choose **Advisories**, and use **Report a vulnerability**. Include the affected Forma version or commit, operating system and launch environment, a minimal reproduction, and the impact you observed.

Do not put exploit details, credentials or personal project data in a public issue. If the private reporting button is unavailable, open a brief issue asking the repository owner to enable a private reporting channel, without disclosing the exploit. No maintainer email address is configured by this source package.

Check the latest published release or the current default branch when practical, and state the exact version you tested. The repository does not declare a separate long-term-support branch.

## Relevant boundaries

Forma can execute Python and Rust code contained in a project. Preview and Run request consent for projects containing code; the code editor has an explicit Test code action with an execution notice. Approved code runs with the current account's permissions, and generated applications execute their embedded logic on relevant events. Time and output limits help contain runaway jobs; they do not isolate approved code from the user's files or network.

Security-relevant reports include unexpected code execution without the intended user action, unsafe handling of project files or recovery data, unintended file replacement, argument injection through launcher paths, and disclosure of private data. Ordinary build failures or missing GTK packages can use the public bug-report form.

## Repository-owner setup

For a public repository, enable the reporting channel before directing users to it:

1. Open repository **Settings**.
2. In the security settings, open **Advanced Security**.
3. Enable **Private vulnerability reporting**.
4. Confirm that **Security → Advisories** offers **Report a vulnerability** to reporters.

The feature is separate from this file. Adding `SECURITY.md` does not enable private reporting automatically. See GitHub's [configuration instructions](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository) and [private-reporting guide](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately).
