## 2026-05-18 - Insecure Shell Command Construction in Grep Tool
**Vulnerability:** Command injection vulnerability in the AI Grep tool due to insecure manual string interpolation and insufficient escaping of user-provided queries.
**Learning:** Manual string interpolation using custom helpers like `escape_double_quotes` is error-prone and often insufficient for preventing command injection, especially when dealing with complex shell environments like PowerShell vs. Posix. The `warp_util::path::ShellFamily::shell_escape` utility provides a more robust and standardized way to handle escaping.
**Prevention:** Always use the `warp_util::path::ShellFamily::shell_escape` utility when constructing shell commands from user-provided input. Avoid manual string interpolation for command arguments.
