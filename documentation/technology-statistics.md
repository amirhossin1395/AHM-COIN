# AHMCOIN Technology and Source-Language Statistics

**Method:** sum of source-file bytes present in the repository. Documentation, dependencies, build output, and cache directories are excluded.

**Important:** this is a project-generated report and lists AHMDev as its own language. GitHub's native Languages bar is calculated by GitHub Linguist; until AHMDev is defined in Linguist, it cannot appear there as a distinct language.

| Language | Source bytes | Share of counted source | Status |
|---|---:|---:|---|
| AHMDev | 1,105 | 0.53% | Developer scripts; validated in CI |
| C | 1,654 | 0.80% | Native C11 utilities; tested in CI |
| C++ | 1,633 | 0.79% | Native C++20 utilities; tested in CI |
| Rust | 138,314 | 66.59% | Experimental ledger, transaction execution, bounded TCP transport, persistent mempool, trusted-peer sync, and hardened loopback-only read-only JSON-RPC HTTP parser |
| Python | 54,374 | 26.18% | Simulator, tools, wallet, and tests |
| TypeScript | 2,692 | 1.30% | Initial SDK; type-check and build in CI |
| Go | 7,929 | 3.82% | Read-only archive inspector; checksum and metadata tests in CI |

**Total counted source files:** 207,701 bytes.

These percentages measure file size, not quality, progress, speed, or importance. Real source and test files are counted. Files with the .ahmdev extension are counted separately and are never mislabelled as Python or another language.

Rebuild: python scripts/language_stats.py; verify without writing: python scripts/language_stats.py --check.

Copyright C-2026
