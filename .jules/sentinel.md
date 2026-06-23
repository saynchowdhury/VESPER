## 2026-05-23 - Exposed Secrets and Hardcoded Identifiers

**Vulnerability:** The root-level `.ENV` file containing live Cloudflare and Groq API keys was being tracked by Git. Additionally, the Cloudflare Account ID was hardcoded as a literal string `"VESPER_CF_ID"` within an API URL in the source code.

**Learning:** Lack of a `.gitignore` file at the repository root allowed sensitive environment files to be accidentally committed. Hardcoding placeholders like `"VESPER_CF_ID"` in strings instead of using dynamic environment variable lookups leads to fragile and potentially insecure code.

**Prevention:** Always initialize a repository with a robust `.gitignore` that excludes environment files (`.ENV`, `.env`). Use environment variable lookups (`std::env::var`) for all external identifiers and credentials, even in development or white-labeling phases. Provide a `.ENV.example` template to guide developers.
