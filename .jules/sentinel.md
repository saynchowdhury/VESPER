## 2026-06-25 - Command Injection in Grep Tool
**Vulnerability:** The AI-driven grep tool used manual string interpolation for shell commands, only escaping double quotes. This allowed arbitrary command execution via crafted queries or paths.
**Learning:** Manual escaping is fragile. Existing utilities like `warp_util::path::ShellFamily` provide multi-platform (POSIX and PowerShell) shell escaping and should be prioritized.
**Prevention:** Always use `warp_util::path::ShellFamily::shell_escape` when constructing shell commands from user or agent-provided input.
