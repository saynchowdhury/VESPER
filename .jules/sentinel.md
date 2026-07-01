## 2026-06-28 - Secure Command Construction for AI Shell Tools

**Vulnerability:** Command injection vulnerability in the Grep AI tool. Manual string interpolation and insufficient escaping (simple double-quote replacement) allowed an AI agent (or a malicious prompt) to execute arbitrary shell commands by crafting a query or path with shell metacharacters like `;`, `&`, or `|`.

**Learning:** Manual escaping logic is often incomplete and fails to account for the nuances of different shell families (POSIX vs. PowerShell). This codebase already has a robust utility in `warp_util::path::ShellFamily::shell_escape` which is designed for this exact purpose, but it wasn't being used in all tool execution paths.

**Prevention:** Always use the standardized `shell_escape` utility from `warp_util` when constructing shell commands from external or user-provided input. Avoid manual string manipulation for shell arguments. Ensure function signatures that execute commands accept a `ShellType` or `ShellFamily` to select the correct escaping strategy.

## 2026-06-28 - Prevention of Secret Leaks in Forked Repositories

**Vulnerability:** Sensitive environment files (`.ENV`) containing live API keys were being tracked by Git in the project root.

**Learning:** In a white-label fork, developers might inadvertently commit sensitive configuration files if they are not explicitly excluded by a root-level `.gitignore`. The sub-directories (`warp-source/`, `landingpage/`) had their own `.gitignore` files, but the root did not.

**Prevention:** Always establish a root-level `.gitignore` that excludes `.ENV`, `.env`, and other common sensitive patterns. Provide a `.ENV.example` file with redacted placeholders as a safe template for other developers. Use `git ls-files` to verify that sensitive files are not being tracked.
