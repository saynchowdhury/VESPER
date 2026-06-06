## 2025-05-14 - Command Injection in Grep Tool
**Vulnerability:** Manual shell command construction using string interpolation and insufficient escaping (only replacing `"` with `\"`) in `warp-source/app/src/ai/blocklist/action_model/execute/grep.rs`. This allowed potential arbitrary command execution via malicious queries or paths.
**Learning:** Manual escaping is fragile and shell-dependent. Standardizing on a centralized, shell-aware escaping utility is essential for security.
**Prevention:** Use `warp_util::path::ShellFamily::shell_escape` for all shell command construction from external or agent-provided inputs. Arguments should be passed to the command string without surrounding quotes, as the utility handles necessary quoting and escaping.
