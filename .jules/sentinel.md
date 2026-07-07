# Sentinel Security Journal

## 2026-06-25 - Exposed Secrets in Version Control
**Vulnerability:** A .ENV file containing live Cloudflare and Groq API keys was tracked in Git.
**Learning:** Sensitive configuration files were accidentally committed during the initial white-labeling setup.
**Prevention:** Always implement a root-level .gitignore to exclude .env files and provide a .ENV.example template for developers.

## 2026-06-25 - Hardcoded Placeholder in API URL
**Vulnerability:** The Cloudflare account ID 'VESPER_CF_ID' was hardcoded in a URL string literal in server_api.rs.
**Learning:** Placeholders intended for substitution were left as hardcoded literals in the source code.
**Prevention:** Use environment variables for all infrastructure IDs and configuration to ensure flexibility and security across different environments.
