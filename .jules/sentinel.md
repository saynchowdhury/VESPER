# Sentinel Security Journal

## 2026-06-15 - [CRITICAL] Secret Exposure in Version Control
**Vulnerability:** Found a `.ENV` file containing live Cloudflare and Groq API keys being tracked by Git in the root directory.
**Learning:** The project lacked a root-level `.gitignore` file, and the `.ENV` file was explicitly added to the repository, likely during the initial setup of the Vesper white-label fork.
**Prevention:** Always implement a robust `.gitignore` from the start that excludes all environment configuration files. Use `.env.example` templates to guide configuration without exposing real secrets. Verify tracked files using `git ls-files` regularly.
