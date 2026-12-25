# رابط خط فرمان دفترکل محلی Rust

**وضعیت:** رابط خط فرمان آزمایشی محلی؛ وضعیت بررسی CI از طریق گردش‌کار مخزن پیگیری می‌شود.

ساخت و اجرای تست‌ها از ریشه مخزن:

```bash
cargo test --manifest-path rust/Cargo.toml --all-targets
cargo build --manifest-path rust/Cargo.toml --release --bin ahmcoin-node
```

دستورها:

```bash
ahmcoin-node init --data ./data/devnet.json
ahmcoin-node status --data ./data/devnet.json
ahmcoin-node verify --data ./data/devnet.json
ahmcoin-node apply --data ./data/devnet.json --tx ./transaction.json --producer ahm1...
```

دستور `init` یک دفترکل خالی می‌سازد و اگر فایل وضعیت از قبل وجود داشته باشد، از بازنویسی آن خودداری می‌کند. این دستور هیچ کوینی ایجاد یا به حسابی تخصیص نمی‌دهد. دستور `apply` فایل JSON تراکنش امضاشده را می‌خواند، آن را در هسته Rust اعتبارسنجی می‌کند، تغییر وضعیت را اعمال می‌کند و snapshot جدید را ذخیره می‌کند.

دفترکل خالی موجودی قابل‌خرج ندارد. عمداً هیچ دستور mint/faucet عمومی یا تخصیص دلخواه genesis اضافه نشده است. پیش از ساخت شبکه آزمایشی قابل استفاده، باید مشخصات genesis قطعی، قابل بازبینی و سیاست صدور کوین طراحی شوند.

این ابزار یک دفترکل محلی تک‌پردازه‌ای است؛ نود همتا‌به‌همتا نیست، همتا پیدا نمی‌کند و اجماع یا قابلیت شبکه اصلی ارائه نمی‌دهد.
