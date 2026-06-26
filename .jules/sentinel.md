## 2026-05-22 - Fix command injection in grep tool
**Vulnerability:** Command injection risk due to unsanitized user input (queries and paths) being manually interpolated into shell commands in the `grep` tool.
**Learning:** Manual string interpolation for shell commands is error-prone. Even with partial escaping (like `escape_double_quotes`), attackers can bypass these protections.
**Prevention:** Use standardized shell escaping utilities like `warp_util::path::ShellFamily::shell_escape` for all user-provided inputs in shell commands.
