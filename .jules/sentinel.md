# Sentinel's Security Journal
## 2026-06-11 - Command Injection in AI Grep Tool
**Vulnerability:** The AI Grep tool was using manual string interpolation with insecure escaping functions (`escape_double_quotes`) to build shell commands. This could allow an attacker (or a malicious AI model) to execute arbitrary commands by crafting a query with shell metacharacters that bypass the simple quote escaping.
**Learning:** Manual shell escaping is error-prone and often incomplete. In this case, it only handled double quotes, leaving other metacharacters like backticks, dollar signs, and semicolons vulnerable depending on the shell context.
**Prevention:** Always use a robust, standardized shell escaping utility like `warp_util::path::ShellFamily::shell_escape` that is aware of the target shell's syntax and special characters.

## 2026-06-11 - Exposed Secrets in Git
**Vulnerability:** The `.ENV` file containing real Cloudflare and Groq API keys was being tracked by Git.
**Learning:** Developers sometimes commit `.env` files during rapid prototyping, especially in forks or white-label projects where setup is rushed.
**Prevention:** Maintain a strict `.gitignore` that includes all common environment file patterns (`.env`, `.ENV`, `.env.*`) and provide a redacted `.ENV.example` template instead.
