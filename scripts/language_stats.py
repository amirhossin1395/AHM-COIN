#!/usr/bin/env python3
"""Generate honest, repository-local source-language statistics.

Unlike GitHub Linguist, this report can include the project's custom AHMDev
language without pretending it is another language. Counts are source-file
bytes in the checked-out repository; they are not GitHub's native stats.
"""
from __future__ import annotations

import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUTPUTS = {
    "en": ROOT / "documentation" / "technology-statistics.md",
    "fa": ROOT / "documentation" / "fa" / "technology-statistics.md",
}
LANGUAGES = {
    ".py": "Python", ".rs": "Rust", ".ts": "TypeScript", ".tsx": "TypeScript",
    ".go": "Go", ".c": "C", ".h": "C", ".cpp": "C++", ".cc": "C++",
    ".cxx": "C++", ".hpp": "C++", ".hh": "C++", ".hxx": "C++",
    ".ahmdev": "AHMDev",
}
ORDER = ["AHMDev", "C", "C++", "Rust", "Python", "TypeScript", "Go"]
EXCLUDED_DIRS = {
    ".git", ".venv", "venv", "__pycache__", "node_modules",
    "target", "dist", "build", ".pytest_cache",
}


def collect(root: Path = ROOT) -> dict[str, int]:
    totals = {name: 0 for name in ORDER}
    for path in root.rglob("*"):
        if not path.is_file() or path.is_symlink():
            continue
        relative = path.relative_to(root)
        if any(part in EXCLUDED_DIRS for part in relative.parts):
            continue
        language = LANGUAGES.get(path.suffix.lower())
        if language is not None:
            totals[language] += path.stat().st_size
    return totals


def render(totals: dict[str, int], language: str) -> str:
    total = sum(totals.values())
    if language == "fa":
        lines = [
            "# آمار فناوری و زبان‌های منبع AHMCOIN",
            "",
            "**روش محاسبه:** مجموع بایت فایل‌های منبع موجود در مخزن؛ فایل‌های مستندات، وابستگی‌ها، خروجی ساخت و پوشه‌های کش محاسبه نمی‌شوند.",
            "",
            "**توجه:** این گزارش سفارشی است و AHMDev را به‌عنوان زبان مستقل نشان می‌دهد. نوار Languages خود GitHub با GitHub Linguist محاسبه می‌شود و تا زمانی که AHMDev در فهرست رسمی Linguist تعریف نشود، امکان نمایش آن به‌عنوان یک زبان مستقل در آن نوار وجود ندارد.",
            "",
            "| زبان | حجم کد (بایت) | سهم از کدهای شمرده‌شده | وضعیت |",
            "|---|---:|---:|---|",
        ]
        statuses = {
            "AHMDev": "اسکریپت‌های توسعه؛ بررسی‌شده در CI",
            "C": "ابزارهای بومی C11؛ دارای تست CI",
            "C++": "ابزارهای بومی C++20؛ دارای تست CI",
            "Rust": "دفترکل آزمایشی، قالب canonical بلاک، بازپخش تاریخچه، Mempool، انتقال TCP، پاسخ پذیرش/رد تراکنش، Peer Manager با سقف اتصال و فهرست مجاز، workerهای هم‌زمان TCP، snapshot دائمی ممپول و بازیابی پس از راه‌اندازی مجدد؛ تست‌شده در CI",
            "Python": "شبیه‌ساز، ابزارها، کیف پول و تست‌ها",
            "TypeScript": "SDK اولیه؛ دارای بررسی نوع و build در CI",
            "Go": "بازرس فقط‌خواندنی آرشیو؛ تست checksum و فراداده در CI",
        }
        for name in ORDER:
            size = totals[name]
            share = (size / total * 100) if total else 0
            lines.append(f"| {name} | {size:,} | {share:.2f}% | {statuses[name]} |")
        lines += [
            "",
            f"**مجموع فایل‌های منبع شمرده‌شده:** {total:,} بایت.",
            "",
            "این درصدها سهم حجم فایل‌ها هستند، نه معیار کیفیت، میزان پیشرفت، سرعت یا اهمیت هر زبان. تست‌ها و فایل‌های منبع واقعی شمرده می‌شوند. فایل‌های .ahmdev به‌صورت مستقل شمرده می‌شوند و به Python یا زبان دیگری نسبت داده نمی‌شوند.",
            "",
            "برای بازتولید: python scripts/language_stats.py و برای بررسی بدون تغییر فایل‌ها: python scripts/language_stats.py --check.",
            "",
            "Copyright C-2026",
        ]
    else:
        lines = [
            "# AHMCOIN Technology and Source-Language Statistics",
            "",
            "**Method:** sum of source-file bytes present in the repository. Documentation, dependencies, build output, and cache directories are excluded.",
            "",
            "**Important:** this is a project-generated report and lists AHMDev as its own language. GitHub's native Languages bar is calculated by GitHub Linguist; until AHMDev is defined in Linguist, it cannot appear there as a distinct language.",
            "",
            "| Language | Source bytes | Share of counted source | Status |",
            "|---|---:|---:|---|",
        ]
        statuses = {
            "AHMDev": "Developer scripts; validated in CI",
            "C": "Native C11 utilities; tested in CI",
            "C++": "Native C++20 utilities; tested in CI",
            "Rust": "Experimental ledger, canonical block encoding, history replay, mempool, TCP peer transport, transaction accept/reject acknowledgements, bounded peer manager with allowlisting, concurrent TCP workers, persistent mempool snapshot and runtime restart integration; tested in CI",
            "Python": "Simulator, tools, wallet, and tests",
            "TypeScript": "Initial SDK; type-check and build in CI",
            "Go": "Read-only archive inspector; checksum and metadata tests in CI",
        }
        for name in ORDER:
            size = totals[name]
            share = (size / total * 100) if total else 0
            lines.append(f"| {name} | {size:,} | {share:.2f}% | {statuses[name]} |")
        lines += [
            "",
            f"**Total counted source files:** {total:,} bytes.",
            "",
            "These percentages measure file size, not quality, progress, speed, or importance. Real source and test files are counted. Files with the .ahmdev extension are counted separately and are never mislabelled as Python or another language.",
            "",
            "Rebuild: python scripts/language_stats.py; verify without writing: python scripts/language_stats.py --check.",
            "",
            "Copyright C-2026",
        ]
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if generated reports are stale")
    args = parser.parse_args()
    totals = collect()
    failed = False
    for language, output in OUTPUTS.items():
        expected = render(totals, language)
        if args.check:
            actual = output.read_text(encoding="utf-8") if output.exists() else ""
            if actual != expected:
                print(f"STALE: {output.relative_to(ROOT)}")
                print(f"  expected bytes={len(expected.encode('utf-8'))}, actual bytes={len(actual.encode('utf-8'))}")
                mismatch = next((i for i, pair in enumerate(zip(expected, actual)) if pair[0] != pair[1]), min(len(expected), len(actual)))
                print(f"  first mismatch at character {mismatch}")
                print(f"  expected={expected[max(0, mismatch - 40):mismatch + 80]!r}")
                print(f"  actual  ={actual[max(0, mismatch - 40):mismatch + 80]!r}")
                failed = True
            else:
                print(f"OK: {output.relative_to(ROOT)}")
        else:
            output.parent.mkdir(parents=True, exist_ok=True)
            output.write_text(expected, encoding="utf-8")
            print(f"Wrote {output.relative_to(ROOT)}")
    print("Source bytes:", ", ".join(f"{name}={totals[name]}" for name in ORDER))
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
