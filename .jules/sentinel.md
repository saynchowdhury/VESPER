## 2025-05-22 - Command Injection in Grep Tool
**Vulnerability:** Manual and insufficient escaping of user-provided search queries and file paths when constructing shell commands for `grep`, `git grep`, and `Select-String`.
**Learning:** Naive string replacement (e.g., `replace('"', "\\\"")`) is insufficient for security-sensitive command construction as it misses many other shell metacharacters (backticks, subshells, semi-colons, etc.) that can be used for command injection.
**Prevention:** Use standardized, shell-aware escaping utilities like `warp_util::path::ShellFamily::shell_escape` which are designed to handle the full set of special characters for specific shell families (POSIX vs. PowerShell).
