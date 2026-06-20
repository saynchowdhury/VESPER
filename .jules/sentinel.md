## 2026-06-15 - Secure Shell Command Construction in Grep Tool
**Vulnerability:** Insecure manual shell escaping and string interpolation in `GrepExecutor` allowed for potential command injection if user-provided queries or paths contained malicious shell metacharacters.
**Learning:** Manual escaping (e.g., just replacing double quotes) is insufficient across different shells (Bash, Zsh, Fish, PowerShell). The project provides a robust `ShellFamily::shell_escape` utility in `warp_util::path` that handles these complexities correctly based on the target shell.
**Prevention:** Always use `warp_util::path::ShellFamily::shell_escape` when constructing shell commands from variables. Never use manual string interpolation for command arguments.
