# Security policy

## Report a vulnerability

Do not open a public issue. Use "Report a vulnerability" under the Security tab
of <https://github.com/opcs-rust/opcs-rust>, or email
<joel@joelparkerhenderson.com> with "security" in the subject.

Include the crate and version, an input that triggers the problem, what happens,
and what you expected. Never include real patient data.

One person maintains this project, so responses are best effort, with no promised
time. Details stay private until a fixed version is published.

## Supported versions

Only the newest release is supported. Fixes are not backported.

## In scope

- A panic, a hang, or unbounded resource use on any input.
- A check that silently accepts or changes a code because of crafted input.
- A problem in the release workflow or the published binaries.

A wrong or missing coding rule is an ordinary bug: please open an issue.

## What to rely on

- No `unsafe` code, and no dependencies outside this workspace.
- The libraries use no network, environment variables or subprocesses.
  `Classification::from_reader` reads only the reader you pass; the `opcs`
  command opens only the file you name.
- Release archives come with a `SHA256SUMS` file. They are not signed.
