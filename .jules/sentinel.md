## 2026-05-15 - Command Injection in Grep Tool
**Vulnerability:** User-provided queries and file paths were manually escaped using insecure string replacement (only escaping double quotes) before being interpolated into shell commands for `git grep` and `grep`.
**Learning:** Manual escaping is error-prone and often misses shell-specific meta-characters (like `;`, `&`, `|`, `$()`, etc.) that can lead to arbitrary command execution.
**Prevention:** Use standardized shell-escaping utilities like `ShellFamily::shell_escape` that handle all meta-characters based on the target shell's rules.

## 2026-05-15 - Secret Exposure in Repository
**Vulnerability:** The `.ENV` file containing active API keys for Cloudflare and Groq was tracked by Git.
**Learning:** Sensitive configuration files should never be committed to the repository, even if they are intended for internal use only.
**Prevention:** Always include sensitive filenames in the root `.gitignore` and provide a redacted template (e.g., `.ENV.example`) for other developers to use. Use `git rm --cached` to remove accidentally tracked secrets from the index.
