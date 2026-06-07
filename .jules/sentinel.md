# Sentinel Security Journal

## 2026-06-07 - Exposed .ENV file in Git tracking
**Vulnerability:** The `.ENV` file containing production API keys for Cloudflare and Groq was committed to the repository and tracked by Git.
**Learning:** Root-level configuration files can easily be overlooked if a project-wide `.gitignore` is not present or explicit about sensitive files.
**Prevention:** Always initialize a repository with a robust `.gitignore` that includes common sensitive filenames like `.env`, `.ENV`, and `*.key`. Provide a `.ENV.example` for developers to use as a template.
