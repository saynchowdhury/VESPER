# Sentinel Security Journal

## 2026-04-29 - Exposed API Keys in Root .ENV File
**Vulnerability:** A `.ENV` file containing valid Cloudflare and Groq API keys was committed to the repository and tracked by Git.
**Learning:** Even if a file is named `.ENV`, it is not automatically ignored by Git unless specified in a `.gitignore` file.
**Prevention:** Always include `.ENV` and other sensitive file patterns in a root-level `.gitignore` and provide a redacted `.ENV.example` template for development. Use `git rm --cached` to untrack files that were accidentally committed.
