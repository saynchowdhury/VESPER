## 2026-06-15 - Command Injection in Grep tool

**Vulnerability:** User-provided search queries and file paths were improperly escaped when constructing shell commands for `git grep`, `grep`, and PowerShell's `Select-String`. The implementation used manual double-quote replacement (`s.replace('"', "\\\"")`), which is insufficient against sophisticated shell metacharacter injection.

**Learning:** Manual string interpolation for shell commands is inherently risky. Even "common" escaping patterns like escaping double quotes do not account for all shell-specific special characters (e.g., `$()`, `` ` ` ``, `|`, `;`, etc.) or differences between shell families (POSIX vs. PowerShell).

**Prevention:** Always use established, shell-aware escaping utilities. In this codebase, `warp_util::path::ShellFamily::shell_escape` provides a robust way to escape strings for the specific target shell environment. Standardizing on these utilities ensures defense-in-depth across the application.
