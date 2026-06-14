## 2026-05-28 - Secure Shell Command Construction in Grep Tool
**Vulnerability:** Command injection vulnerability in the Grep tool due to insecure manual string interpolation and insufficient escaping of user-provided queries and file paths.
**Learning:** Manual escaping (e.g., only replacing double quotes) is insufficient to prevent command injection, especially when dealing with multiple shell types (POSIX vs. PowerShell). Robust utilities like `ShellFamily::shell_escape` should always be used for constructing shell commands from external input.
**Prevention:** Use standardized shell escaping utilities provided by the codebase (`warp_util::path::ShellFamily`) instead of ad-hoc string manipulation for any command construction.
