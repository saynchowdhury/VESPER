# Sentinel Security Journal

## 2026-05-22 - [CRITICAL] Exposed Sensitive Credentials in Git History
**Vulnerability:** A `.ENV` file containing active Cloudflare and Groq API keys was being tracked by Git. Additionally, a Cloudflare Account ID was hardcoded in the source code.
**Learning:** Initial project setup or forks can accidentally include sensitive environment files if a proper `.gitignore` is not established immediately. Hardcoded identifiers in URLs are often overlooked as "configuration" but should be externalized to environment variables for security and flexibility.
**Prevention:** Always establish a root-level `.gitignore` that excludes `.ENV` and `.env` files. Provide a `.ENV.example` template with redacted values. Use dynamic environment variable lookups (e.g., `std::env::var`) for all infrastructure identifiers.
