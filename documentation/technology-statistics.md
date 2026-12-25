# AHMCOIN Technology and Source-Language Statistics

**Method:** sum of source-file bytes present in the repository. Documentation, dependencies, build output, and cache directories are excluded.

**Important:** this is a project-generated report and lists AHMDev as its own language. GitHub's native Languages bar is calculated by GitHub Linguist; until AHMDev is defined in Linguist, it cannot appear there as a distinct language.

| Language | Source bytes | Share of counted source | Status |
|---|---:|---:|---|
| AHMDev | 1,105 | 0.79% | Developer scripts; validated in CI |
| C | 1,654 | 1.19% | Native C11 utilities; tested in CI |
| C++ | 1,633 | 1.17% | Native C++20 utilities; tested in CI |
| Rust | 77,736 | 55.90% | Experimental ledger, canonical block encoding, history replay, mempool, TCP peer transport and in-process runtime; tested in CI |
| Python | 54,239 | 39.00% | Simulator, tools, wallet, and tests |
| TypeScript | 2,692 | 1.94% | Initial SDK; type-check and build in CI |
| Go | 0 | 0.00% | No source files in the repository yet; planned technology |

**Total counted source files:** 139,059 bytes.

These percentages measure file size, not quality, progress, speed, or importance. Real source and test files are counted. Files with the .ahmdev extension are counted separately and are never mislabelled as Python or another language.

Rebuild: python scripts/language_stats.py; verify without writing: python scripts/language_stats.py --check.

Copyright C-2026
