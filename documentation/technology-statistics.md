# AHMCOIN Technology and Source-Language Statistics

**Method:** sum of source-file bytes present in the repository. Documentation, dependencies, build output, and cache directories are excluded.

**Important:** this is a project-generated report and lists AHMDev as its own language. GitHub's native Languages bar is calculated by GitHub Linguist; until AHMDev is defined in Linguist, it cannot appear there as a distinct language.

| Language | Source bytes | Share of counted source | Status |
|---|---:|---:|---|
| AHMDev | 1,105 | 0.56% | Developer scripts; validated in CI |
| C | 1,654 | 0.83% | Native C11 utilities; tested in CI |
| C++ | 1,633 | 0.82% | Native C++20 utilities; tested in CI |
| Rust | 128,769 | 64.93% | Experimental ledger, canonical block encoding, history replay, mempool, TCP peer transport, transaction acknowledgements, bounded peer manager, concurrent workers, persistent mempool recovery, trusted-peer sync, and loopback-only read-only JSON-RPC with bounded block-range pagination; CI pending |
| Python | 54,544 | 27.50% | Simulator, tools, wallet, and tests |
| TypeScript | 2,692 | 1.36% | Initial SDK; type-check and build in CI |
| Go | 7,929 | 4.00% | Read-only archive inspector; checksum and metadata tests in CI |

**Total counted source files:** 198,326 bytes.

These percentages measure file size, not quality, progress, speed, or importance. Real source and test files are counted. Files with the .ahmdev extension are counted separately and are never mislabelled as Python or another language.

Rebuild: python scripts/language_stats.py; verify without writing: python scripts/language_stats.py --check.

Copyright C-2026
