# Sentinel Security Journal - Vesper

This journal tracks critical security learnings in accordance with Sentinel's instructions.

## 2026-06-15 - Exposure of Credentials and Hardcoded Secrets
**Vulnerability:** Live API keys for Cloudflare and Groq were committed to the Git repository in a root `.ENV` file, and the Cloudflare Account ID (`VESPER_CF_ID`) was hardcoded as a fallback string literal in the server API codebase.
**Learning:** Hardcoded credentials and secrets within source control or config files create immediate exposure risk when codebases are published or shared. Hardcoded strings like `"VESPER_CF_ID"` should always be dynamically retrieved from the runtime environment with safe, standard defaults rather than baked into source files.
**Prevention:**
1. Use `.gitignore` to explicitly exclude all `.ENV`, `.env`, and credential configuration files from being tracked by git.
2. Provide a `.ENV.example` template with fake placeholder values.
3. Access configuration variables and secrets at runtime via safe dynamic lookups like `std::env::var(...)` instead of string literals.
