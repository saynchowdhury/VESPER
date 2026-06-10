# Sentinel Security Journal

## 2026-05-15 - Command Injection in Grep Action
**Vulnerability:** User-provided queries and paths were manually interpolated into shell commands using insecure string replacement (`escape_double_quotes`).
**Learning:** Manual escaping is fragile and fails to account for the variety of special characters that can trigger command injection across different shells (Bash vs. PowerShell).
**Prevention:** Use standardized shell escaping utilities like `warp_util::path::ShellFamily::shell_escape` which are designed to handle shell-specific meta-characters correctly.

## 2026-05-15 - Hardcoded Secrets and Cloudflare IDs
**Vulnerability:** A `.ENV` file containing live API keys was tracked in Git, and a Cloudflare Account ID was hardcoded in the server API configuration.
**Learning:** Hardcoding identifiers and tracking environment files in Git exposes sensitive information and makes the application difficult to configure across different environments.
**Prevention:** Always exclude environment files in the root `.gitignore`, provide a `.ENV.example` template, and use environment variables for all sensitive or environment-specific configurations.
