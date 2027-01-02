<!-- Title: Conventional Commits, e.g. `fix(parser): stop at nested fences`. See CONTRIBUTING.md. -->

## Summary

<!-- What changes and why. -->

Closes #

## Type of change

- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation
- [ ] Refactor, performance, tests, build or CI

## Checklist

- [ ] The title follows Conventional Commits, and every commit is signed off (`git commit -s`).
- [ ] `cargo test --locked --features napi`, clippy, `cargo fmt --check` and `cargo llvm-cov` (no uncovered lines) pass locally, and a fix adds a regression test.
- [ ] `index.js` and `index.d.ts` are regenerated with `bun run build` when the version or the exported API changes.
- [ ] `reuse lint` passes: new files have license information.
- [ ] Documentation is updated where behavior changes.
- [ ] No secrets, credentials or personal data are added.
