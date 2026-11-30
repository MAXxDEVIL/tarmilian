# Security policy

## Supported versions

Only the latest minor release is supported.

## Reporting a vulnerability

Please do not open a public issue for security problems. Report them privately
via [GitHub Security Advisories](https://github.com/MAXxDEVIL/tarmilian/security/advisories/new)
or email the maintainer listed on the GitHub profile. You can expect an initial
reply within a week.

## Scope and threat model

tarmilian is a local configuration tool. It reads palette files and writes
rendered configs under your home directory. Relevant concerns:

- **Template content is trusted.** Templates are user-editable files; they are
  rendered as text, not executed. If you run a template from an untrusted
  source, review it first — it becomes shell/fastfetch configuration.
- **Hooks execute the binary.** `tarmilian install` writes a small shell hook
  that runs `tarmilian apply`. The hook is generated, marked executable, and
  recorded in the manifest for removal by `uninstall`.
- **No network access by default.** `install`, `apply`, `status`, `watch` and
  `doctor` never download anything. The only request is the opt-in
  `tarmilian version --check`, which queries the GitHub releases API through
  `curl` or `wget` and caches the result for 24 hours under
  `$XDG_STATE_HOME/tarmilian/`. Upgrades otherwise arrive through your package
  manager.
- **File permissions.** Rendered files are written with mode `0644`. Backups
  keep their original permissions.

If you believe any of these assumptions can be violated by a crafted palette
or config file, please report it.
