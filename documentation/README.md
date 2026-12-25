# مستندات AHMCOIN | AHMCOIN Documentation

**زبان‌های رسمی مستندات / Official documentation languages:** فارسی و انگلیسی / Persian and English  
**کپی‌رایت / Copyright:** C-2026

AHMCOIN یک پروژه پژوهشی و نمونه‌سازی بلاکچین است. اسناد، پیشنهاد طراحی را از قابلیت پیاده‌سازی‌شده جدا می‌کنند. نسخه فارسی و انگلیسی هر سند باید از نظر ساختار، دامنه و وضعیت فنی هماهنگ بمانند.

AHMCOIN is a blockchain research and prototyping project. Documentation distinguishes design proposals from implemented capabilities. Persian and English versions must remain aligned in structure, scope, and technical status.

## راهنمای زبان / Language guide

- [شروع و معرفی فارسی](../README.fa.md)
- [English project README](../README.md)
- فایل‌های انگلیسی در پوشه documentation/ نگهداری می‌شوند.
- ترجمه‌های فارسی در documentation/fa/ نگهداری می‌شوند.
- نام فایل‌ها، کد، فرمان‌ها، شناسه‌ها و اصطلاحات برنامه‌نویسی در هر دو زبان یکسان می‌مانند.
- هر تغییر در کد یا مشخصات باید هم‌زمان در هر دو زبان مستند شود.
- در صورت اختلاف نسخه‌ها، وضعیت واقعی کد و تست‌ها مرجع ادعای پیاده‌سازی است.

## فهرست اسناد / Document index

| موضوع | فارسی | English |
|---|---|---|
| وضعیت حساب و اعتبارسنجی تراکنش | [فارسی](fa/account-state-prototype.md) | [English](account-state-prototype.md) |
| اقتصاد اسلامی و توکنومیک | [فارسی](fa/advanced-islamic-tokenomics.md) | [English](advanced-islamic-tokenomics.md) |
| معماری رقابتی | [فارسی](fa/competitive-architecture.md) | [English](competitive-architecture.md) |
| شبیه‌ساز اقتصادی | [فارسی](fa/economic-simulator.md) | [English](economic-simulator.md) |
| نقشه راه قابلیت‌ها | [فارسی](fa/global-crypto-feature-roadmap.md) | [English](global-crypto-feature-roadmap.md) |
| مدل اقتصادی اسلامی | [فارسی](fa/islamic-economic-model.md) | [English](islamic-economic-model.md) |
| نود تست‌نت محلی | [فارسی](fa/local-testnet-node.md) | [English](local-testnet-node.md) |
| آزمایشگاه مهندسی معکوس | [فارسی](fa/reverse-engineering-lab.md) | [English](reverse-engineering-lab.md) |
| شاخص ارزش‌گذاری | [فارسی](fa/valuation-index-specification.md) | [English](valuation-index-specification.md) |
| کیف پول و تراکنش امضاشده | [فارسی](fa/wallet-and-signed-transactions.md) | [English](wallet-and-signed-transactions.md) |
| معماری مهندسی چندزبانه | [فارسی](fa/polyglot-engineering-architecture.md) | [English](polyglot-engineering-architecture.md) |
| ابزارهای بومی C11 و C++20 | [فارسی](fa/native-c-cpp.md) | [English](native-c-cpp.md) |
| بررسی تراکنش امضاشده در Rust | [فارسی](fa/rust-signed-transaction-verification.md) | [English](rust-signed-transaction-verification.md) |
| اجرای بلاک | [فارسی](fa/block-execution.md) | [English](block-execution.md) |
| ذخیره و بازپخش تاریخچه بلاک | [فارسی](fa/block-history-archive.md) | [English](block-history-archive.md) |
| حافظه موقت تراکنش‌ها (Mempool) | [فارسی](fa/transaction-mempool.md) | [English](transaction-mempool.md) |
| ارتباط TCP بین نودها | [فارسی](fa/p2p-transport.md) | [English](p2p-transport.md) |
| زمان اجرای یکپارچه نود Rust | [فارسی](fa/node-runtime.md) | [English](node-runtime.md) |
| ذخیره‌سازی وضعیت دفترکل Rust | [فارسی](fa/ledger-persistence.md) | [English](ledger-persistence.md) |
| ذخیره‌سازی دائمی ممپول | [فارسی](fa/mempool-persistence.md) | [English](mempool-persistence.md) |
| همگام‌سازی زنجیره از همتای مورداعتماد | [فارسی](fa/chain-sync.md) | [English](chain-sync.md) |
| رابط JSON-RPC محلی | [فارسی](fa/json-rpc.md) | [English](json-rpc.md) |
| SDK تایپ‌اسکریپت JSON-RPC | [راهنمای SDK](../sdk/typescript/README.md) | [SDK guide](../sdk/typescript/README.md) |
| پیش‌نویس پروتکل اجماع | [فارسی](fa/consensus-protocol-draft.md) | [English](consensus-protocol-draft.md) |
| مدل تهدید امنیتی | [فارسی](fa/security-threat-model.md) | [English](security-threat-model.md) |
| وضعیت شبکه و آمادگی انتشار عمومی | [فارسی](fa/mainnet-readiness.md) | [English](mainnet-readiness.md) |
| رابط خط فرمان دفترکل محلی Rust | [فارسی](fa/rust-local-ledger-cli.md) | [English](rust-local-ledger-cli.md) |
| بازرس آرشیو Go | [فارسی](fa/go-archive-inspector.md) | [English](go-archive-inspector.md) |
| آمار زبان‌های منبع و فناوری | [فارسی](fa/technology-statistics.md) | [English](technology-statistics.md) |

## وضعیت صداقت فنی / Technical truthfulness

وجود یک سند به معنی پیاده‌سازی قابلیت نیست. اجرای دفترکل و بلاک در Rust محلی است؛ ممپول دائمی و انتقال TCP به‌وسیله NodeRuntime و یک سرویس آزمایشی با workerهای هم‌زمان و سقف مشخص به هم متصل شده‌اند؛ هر اتصال یک پیام می‌پذیرد و سرویس برای شبکه عمومی آماده نیست. دستور sync همگام‌سازی صفحه‌بندی‌شده و append-only از همتای مورداعتماد را فراهم می‌کند، نه Fork Choice یا Reorganization. ابزار Go فقط آرشیو را بررسی می‌کند و مرجع اعتبارسنجی زنجیره نیست. هیچ شبکه اصلی، ذخیره واقعی، اوراکل قیمت زنده یا تأییدیه امنیتی/شرعی از این اسناد نتیجه نمی‌شود.

A document does not prove a feature is implemented. Rust now has an experimental bounded-concurrency TCP daemon joining local block execution, persistent mempool recovery, and P2P messages. It processes one message per connection. A manual paginated trusted-peer sync command appends and validates blocks, but does not implement fork choice or reorganization. An experimental read-only JSON-RPC API is also available on loopback only; it has no TLS or authentication and is not suitable for public access. It exposes chain status, block-by-height, bounded block-range pagination, account, and mempool status. This is not a production or public network node. The TCP handshake does not authenticate peer identities, and there is no production consensus, mainnet, real reserves, live price oracle, or security/Sharia certification.
