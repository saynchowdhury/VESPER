## 2026-06-15 - Exposed Secrets and Hardcoded Configuration

**Vulnerability:** A `.ENV` file containing live Cloudflare and Groq API keys was being tracked by Git. Additionally, a Cloudflare account ID was hardcoded in the `server_api.rs` configuration.

**Learning:** Early-stage white-labeling efforts often prioritize speed, leading to secrets being committed in local environment files that are then accidentally pushed to the repository. Hardcoding configuration like account IDs in the source code hinders security and deployment flexibility.

**Prevention:**
1. Maintain a root-level `.gitignore` that explicitly excludes `.ENV`, `.env`, and all variants.
2. Provide a `.ENV.example` template with redacted placeholders to guide developers without exposing real secrets.
3. Use `git rm --cached` to immediately untrack accidentally committed sensitive files.
4. Use environment variables for all sensitive or deployment-specific configuration (e.g., API keys, account IDs) rather than hardcoding them in the source.
