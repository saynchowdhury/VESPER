# Sentinel Security Journal 🛡️

## 2026-06-20 - Exposed Secrets in Version Control
**Vulnerability:** A root-level `.ENV` file containing live Cloudflare and Groq API keys was being tracked by Git.
**Learning:** Initial project setup for the Vesper white-label fork included sensitive environment variables in the repository root without a corresponding `.gitignore` entry.
**Prevention:** Always implement a root-level `.gitignore` that excludes `.ENV` and `.env.*` files immediately upon project initialization. Provide a redacted `.ENV.example` as a safe template.

## 2026-06-20 - Command Injection in Grep Tool
**Vulnerability:** The AI grep tool in `warp-source/app/src/ai/blocklist/action_model/execute/grep.rs` used insecure manual string interpolation for shell commands.
**Learning:** Relying on simple `replace` helpers for double quotes is insufficient for robust shell escaping across different shell families (POSIX vs. PowerShell).
**Prevention:** Use standardized shell escaping utilities like `warp_util::path::ShellFamily::shell_escape` for all user-controlled inputs in shell commands.
