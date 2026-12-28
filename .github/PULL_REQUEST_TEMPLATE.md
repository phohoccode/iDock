## Summary

<!-- Briefly describe what this PR changes and why. -->

## Type of Change

- [ ] Bug fix (`fix`)
- [ ] New feature (`feat`)
- [ ] Performance improvement (`perf`)
- [ ] Documentation (`docs`)
- [ ] Refactor / chore (`refactor` / `chore`)
- [ ] Tests / benchmarks (`test`)

## Related Issue(s)

<!-- e.g., Fixes #123 -->

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu`
- [ ] `cargo test --locked --workspace --lib --target x86_64-pc-windows-gnu`
- [ ] `cargo test --locked --bin idock --target x86_64-pc-windows-gnu`
- [ ] Native media probe (if video/media touched): `.\scripts\test-native-media.ps1 -Policy advisory -Codecs h264,hevc -Target x86_64-pc-windows-gnu`
- [ ] Website checks (if `website/` touched): `npm test` and `npm run build`
- [ ] Performance benchmarks run on `--release` builds (clearly labeled **synthetic** vs **physical device**)

## Testing Notes

<!-- Summarize commands run, environment, and whether physical hardware was tested. -->

## Checklist

- [ ] Changes are narrowly scoped (no unrelated refactors).
- [ ] No new dependencies added without license compatibility review.
- [ ] No pairing records, tokens, credentials, unredacted UDIDs/IPs, or personal paths committed.
- [ ] Documentation updated if CLI flags, config, or user-facing behavior changed.
- [ ] Release version in `Cargo.toml` was **not** bumped and no release tag was pushed.
