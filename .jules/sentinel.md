## 2026-06-08 - Secrets and Command Injection

**Vulnerability:**
1. Hardcoded Cloudflare and Groq API keys were exposed in a tracked `.ENV` file.
2. Realistic-looking OpenAI and Anthropic API keys in test files could trigger secret scanners.
3. Manual shell escaping in `grep.rs` (only replacing double quotes) was insufficient to prevent command injection from other special characters like `;`, `&`, `|`, `$`, etc.

**Learning:**
The repository lacked a root-level `.gitignore` and `.ENV.example`, leading to accidental tracking of secrets. Test data used realistic formats that hit scanner regexes. Manual interpolation of shell commands is highly prone to injection vulnerabilities, even when some escaping is attempted.

**Prevention:**
- Always exclude `.ENV` and `.env` in a root-level `.gitignore`.
- Provide a `.ENV.example` template with redacted placeholders.
- Use obviously dummy but valid placeholders in tests (e.g., `sk-ABC...`).
- Mandatory use of `warp_util::path::ShellFamily::shell_escape` for all shell command construction to ensure comprehensive meta-character escaping across different shell families (POSIX/PowerShell).
