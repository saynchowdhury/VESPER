## 2026-06-05 - Exposed secrets in version control
**Vulnerability:** Found a `.ENV` file containing live Cloudflare and Groq API keys tracked by Git.
**Learning:** A missing root-level `.gitignore` allowed sensitive environment files to be committed, exposing credentials to anyone with access to the repository.
**Prevention:** Always implement a root `.gitignore` that explicitly excludes `.ENV`, `.env.*`, and other sensitive configuration files. Provide a redacted `.ENV.example` to guide developers.
