## 2026-06-18 - Exposed .ENV in Version Control
**Vulnerability:** The root `.ENV` file containing sensitive API keys (Cloudflare, Groq) was tracked by Git.
**Learning:** Even with a `.gitignore` in subdirectories (like `landingpage/`), a root-level `.ENV` can be accidentally committed if there isn't a root-level `.gitignore`.
**Prevention:** Always establish a root-level `.gitignore` that explicitly excludes environment configuration files like `.ENV` and `.env`. Provide a `.ENV.example` as a safe alternative.

## 2026-06-18 - Hardcoded Configuration in Server API
**Vulnerability:** A literal string `VESPER_CF_ID` was hardcoded in the Cloudflare API base URL in `warp-source/app/src/server/server_api.rs`.
**Learning:** Developers might use placeholders during development and forget to replace them with dynamic lookups.
**Prevention:** Audit codebase for literal strings that match environment variable names and replace them with `std::env::var` lookups.
