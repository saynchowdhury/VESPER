## 2025-05-14 - Secure Shell Command Construction

**Vulnerability:** Command injection vulnerability in the Grep tool (`warp-source/app/src/ai/blocklist/action_model/execute/grep.rs`). The code used manual string interpolation and insufficient quote escaping (`escape_double_quotes`), allowing attackers to execute arbitrary subcommands via `$(...)` or backticks.

**Learning:** Manual escaping of shell-active characters is error-prone. Even wrapping inputs in double quotes is insufficient in POSIX shells if characters like $ and ` are not escaped.

**Prevention:** Always use centralized, shell-aware escaping utilities like `warp_util::path::ShellFamily::shell_escape` instead of ad-hoc string replacement when constructing shell commands from user-provided inputs.
