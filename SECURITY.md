# Security Policy

## Supported versions

Only the latest published release (the `up2down` crate and the `@up2down/up2down` npm package) receives security fixes.

## Reporting a vulnerability

Please report vulnerabilities privately through [GitHub security advisories](https://github.com/farhnkrnapratma/up2down/security/advisories/new) or by email to [contact@fkp.my.id](mailto:contact@fkp.my.id). Do not open a public issue, discussion or pull request for a suspected vulnerability before it is fixed.

Please include a description of the problem and its impact, steps to reproduce (a proof of concept if you have one), and the version or commit you tested.

## Scope

In scope are flaws in the converter and its Node.js and WebAssembly bindings, in particular unsafe links or HTML surviving conversion, and input that crashes or exhausts the converter. Third-party dependencies and services are out of scope; report those to their maintainers.

## What to expect

up2down is maintained by one person, so responses are best-effort: an acknowledgment within a week, and a fix prioritized by severity. Please allow time for a fix before any public disclosure. Valid reports are credited, with your permission, in the release notes.
