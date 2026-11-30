## Summary

<!-- What does this change and why? -->

## Type of change

- [ ] Bug fix
- [ ] New provider
- [ ] New template / app
- [ ] Installer / lifecycle
- [ ] Integration (hook, watch, systemd)
- [ ] Documentation
- [ ] Refactor / tests only

## Testing

<!-- Commands run and what they showed. -->

```console
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- [ ] Added or updated fixtures / snapshots
- [ ] `tarmilian status` and `tarmilian doctor` still behave
- [ ] Uninstall restores the previous state (if lifecycle changed)

## Checklist

- [ ] Documentation updated
- [ ] CHANGELOG entry added under `[Unreleased]`
- [ ] No changes under `/usr/share/omarchy`
