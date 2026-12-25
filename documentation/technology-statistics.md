# AHMCOIN Technology and Source-Language Statistics

**Method:** sum of source-file bytes present in the repository. Documentation, dependencies, build output, and cache directories are excluded.

**Important:** this is a project-generated report and lists AHMDev as its own language. GitHub's native Languages bar is calculated by GitHub Linguist; until AHMDev is defined in Linguist, it cannot appear there as a distinct language.

| Language | Source bytes | Share of counted source | Status |
|---|---:|---:|---|
| AHMDev | 1,105 | 0.69% | Developer scripts; validated in CI |
| C | 1,654 | 1.04% | Native C11 utilities; tested in CI |
| C++ | 1,633 | 1.02% | Native C++20 utilities; tested in CI |
| Rust | 90,380 | 56.58% | Experimental ledger, canonical block encoding, history replay, mempool, TCP peer transport, transaction accept/reject acknowledgements, in-process runtime and sequential TCP daemon; tested in CI |
| Python | 54,340 | 34.02% | Simulator, tools, wallet, and tests |
| TypeScript | 2,692 | 1.69% | Initial SDK; type-check and build in CI |
| Go | 7,929 | 4.96% | Read-only archive inspector; checksum and metadata tests in CI |

**Total counted source files:** 159,733 bytes.

These percentages measure file size, not quality, progress, speed, or importance. Real source and test files are counted. Files with the .ahmdev extension are counted separately and are never mislabelled as Python or another language.

Rebuild: python scripts/language_stats.py; verify without writing: python scripts/language_stats.py --check.

Copyright C-2026
