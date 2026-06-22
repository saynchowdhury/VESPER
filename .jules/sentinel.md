# Sentinel's Security Journal

## 2026-05-22 - [Sentinel Initialization]
**Vulnerability:** Command injection in grep tools via manual string concatenation and weak escaping.
**Learning:** Manual escaping and double-quoting of user-provided strings for shell execution is error-prone and vulnerable to injection.
**Prevention:** Use standardized shell escaping utilities like `warp_util::path::ShellFamily::shell_escape` which are aware of different shell escaping rules.
