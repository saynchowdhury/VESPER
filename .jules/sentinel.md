## 2026-06-29 - Initialized Sentinel Journal
**Vulnerability:** Exposed secrets in version control.
**Learning:** Found a .ENV file in the root directory containing live API keys that was being tracked by Git.
**Prevention:** Always include sensitive configuration files in .gitignore and provide redacted examples.
