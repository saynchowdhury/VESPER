# Sentinel's Journal — CRITICAL Security Learnings

## 2026-06-30 - Sensitive Environment Variable Exposure
**Vulnerability:** A `.ENV` file containing live Cloudflare and Groq API keys was tracked in version control, and a Cloudflare account ID was hardcoded in the backend API logic.
**Learning:** Development-time secrets and environment configurations often bypass standard `.gitignore` rules if they are committed early in the project's lifecycle.
**Prevention:** Always implement a root-level `.gitignore` that specifically targets `.ENV` and `.env` files. Provide a `.ENV.example` template with redacted placeholders to guide setup without risking credential exposure. Parameterize all provider-specific identifiers (like account IDs) to ensure they can be rotated via environment variables.

## 2026-06-30 - Workspace Compilation Blockers
**Vulnerability:** Pre-existing compilation errors in workspace dependencies (e.g., `ai` crate's `vesper_router.rs`) can block verification of security fixes in separate packages.
**Learning:** In large Rust workspaces, `cargo check --workspace` may fail due to unrelated experimental or incomplete modules.
**Prevention:** Use targeted compilation checks (e.g., `cargo check -p <package>`) and verify individual file integrity when workspace-wide checks are blocked by known architectural gaps.
