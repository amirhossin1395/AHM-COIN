# AHMCOIN Technology and Source-Language Statistics

**Method:** sum of source-file bytes present in the repository. Documentation, dependencies, build output, and cache directories are excluded.

**Important:** this is a project-generated report and lists AHMDev as its own language. GitHub's native Languages bar is calculated by GitHub Linguist; until AHMDev is defined in Linguist, it cannot appear there as a distinct language.

| Language | Source bytes | Share of counted source | Status |
|---|---:|---:|---|
| AHMDev | 1,105 | 0.61% | Developer scripts; validated in CI |
| C | 1,654 | 0.92% | Native C11 utilities; tested in CI |
| C++ | 1,633 | 0.91% | Native C++20 utilities; tested in CI |
| Rust | 110,593 | 61.37% | Experimental ledger, canonical block encoding, history replay, mempool, TCP peer transport, transaction accept/reject acknowledgements, bounded peer manager with allowlisting, concurrent TCP workers, persistent mempool snapshot and runtime restart integration; tested in CI |
| Python | 54,583 | 30.29% | Simulator, tools, wallet, and tests |
| TypeScript | 2,692 | 1.49% | Initial SDK; type-check and build in CI |
| Go | 7,929 | 4.40% | Read-only archive inspector; checksum and metadata tests in CI |

**Total counted source files:** 180,189 bytes.

These percentages measure file size, not quality, progress, speed, or importance. Real source and test files are counted. Files with the .ahmdev extension are counted separately and are never mislabelled as Python or another language.

Rebuild: python scripts/language_stats.py; verify without writing: python scripts/language_stats.py --check.

Copyright C-2026
