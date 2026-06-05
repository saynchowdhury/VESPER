# Sentinel's Security Journal
## 2026-04-29 - Secure Command Construction in Grep Tool
**Vulnerability:** Command injection in the Grep tool due to manual string interpolation and insecure double-quote escaping in `run_git_grep_command`, `run_grep_command`, and `run_select_string_command`.
**Learning:** Manual escaping of user-provided inputs like queries and file paths is error-prone and shell-dependent. Even seemingly safe helpers like `escape_double_quotes` fail to account for other shell-specific meta-characters.
**Prevention:** Use standardized shell escaping utilities like `warp_util::path::ShellFamily::shell_escape` which are aware of different shell requirements (POSIX vs PowerShell). This pattern ensures that all arguments are safely treated as single words by the target shell.
