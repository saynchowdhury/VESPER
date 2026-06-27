# Sentinel's Security Journal

## 2026-06-27 - Exposed Secrets in Root .ENV
**Vulnerability:** A root-level `.ENV` file containing live Cloudflare and Groq API keys was being tracked by Git.
**Learning:** The project lacked a root `.gitignore`, leading to the accidental inclusion of sensitive environment files that are typically excluded in subdirectories.
**Prevention:** Always implement a root-level `.gitignore` and untrack sensitive files using `git rm --cached` immediately upon discovery. Provide a `.ENV.example` for configuration guidance without leaking secrets.
