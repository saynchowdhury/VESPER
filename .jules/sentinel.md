## 2025-05-15 - Secure Shell Command Construction in AI Tools
**Vulnerability:** Command injection was possible in AI-driven tools (specifically the Grep tool) because shell commands were constructed using manual string interpolation and incomplete escaping (only double quotes were handled).

**Learning:** While the codebase has a `ShellFamily` utility for proper shell-aware escaping, it wasn't consistently used in AI action executors. Manual interpolation like `format!("grep ... \"{}\"", query)` is insufficient as it fails to account for shell metacharacters like `$()`, `` ` ``, or `|`.

**Prevention:** Always use `warp_util::path::ShellFamily` to escape user-provided strings (queries, paths, etc.) before interpolating them into shell commands. Avoid manual quote-wrapping and use `shell_family.shell_escape(input)` which handles both quoting and character escaping appropriate for the target shell (POSIX or PowerShell).
