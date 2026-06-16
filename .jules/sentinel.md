## 2026-06-16 - Exposed Secrets and Hardcoded Infrastructure IDs
**Vulnerability:** A `.ENV` file containing live Cloudflare and Groq API keys was tracked by Git. Additionally, the Cloudflare Account ID was hardcoded into the API base URL in the Rust backend.
**Learning:** The project lacked a root-level `.gitignore` and `.ENV.example`, leading to developers accidentally committing sensitive configuration files. Hardcoded IDs in URLs create both security risks and operational rigidity.
**Prevention:** Always implement a root `.gitignore` from day zero. Use environment variables for all infrastructure identifiers and credentials. Provide a redacted `.ENV.example` to establish safe defaults for contributors.
