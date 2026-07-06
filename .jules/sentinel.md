## 2026-06-25 - Command Injection in Grep Tool
**Vulnerability:** Shell commands (grep, git grep, Select-String) were constructed using manual string interpolation and a weak helper (`escape_double_quotes`) that only escaped quotes. Malicious metacharacters like `$(whoami)` or `| touch /tmp/pwned` could still be executed.
**Learning:** Manual escaping of user-provided strings for shell interpolation is error-prone. Standard libraries or utility functions like `ShellFamily::shell_escape` should always be preferred over local regex-based helpers.
**Prevention:** Use the established `warp_util::path::ShellFamily::shell_escape` pattern which provides a "no-quote representation" by escaping all shell-relevant characters based on the shell family (POSIX vs PowerShell).
