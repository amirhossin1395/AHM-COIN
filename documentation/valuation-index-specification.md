# AHMCOIN — Weighted Valuation Index Specification
**مشخصات اولیه شاخص ترکیبی ارزش‌گذاری AHMCOIN**

- Status: Research specification / Draft v0.1
- Date: 2026-12-25
- Copyright: C-2026
- Implementation: Not implemented; no live price oracle or market peg exists.

> This is an analytical reference-index proposal. It is not a guarantee of market price, redemption, reserve backing, or investment return. The weights are a preliminary project choice and require independent economic, legal, security, and Islamic-finance review.

## 1. Weights

| Factor | Symbol | Weight |
|---|---:|---:|
| USD/IRR reference | D | 5% |
| Global gold price (XAU/USD, troy ounce) | G | 5% |
| Real market supply and demand | M | 30% |
| Actual network utility | U | 20% |
| Audited reserves | R | 20% |
| Network security and activity | S | 10% |
| Global adoption | A | 10% |
| **Total** | | **100%** |

## 2. Composite index

At the baseline date, every component is set to 100. At time t:

`I_t = 0.05D_t + 0.05G_t + 0.30M_t + 0.20U_t + 0.20R_t + 0.10S_t + 0.10A_t`

The resulting index is dimensionless. A value of 100 means the weighted indicators are at their baseline level; 110 means the composite indicator is 10% above baseline. It does **not** mean the market price must rise by 10%.

## 3. Component construction

Every component must be a published, reproducible sub-index with a baseline of 100. No component may be assigned a score based only on subjective claims.

### D — USD/IRR
`D_t = 100 × (USD/IRR_t ÷ USD/IRR_0)`

The data source, market convention, timestamp, treatment of multiple exchange rates, and fallback rules must be disclosed. A single official or market rate may not represent every user's executable exchange rate.

### G — Global gold
`G_t = 100 × (XAU/USD_t ÷ XAU/USD_0)`

Use a defined spot-price benchmark for one troy ounce, with source, timestamp, currency, market-hours handling, and stale-data policy published.

### M — Market supply and demand
Build from independently measured liquidity, order-book depth, executed volume, bid/ask spread, and circulating supply. Exclude wash trading and self-dealing where detectable. Publish the exact sub-weight formula and manipulation controls. Do not equate high trading volume alone with healthy demand.

### U — Actual utility
Use verifiable non-spam usage such as settled payments, active applications, repeat merchant usage, developer activity, and service reliability. Exclude bot activity, incentivized loops, and duplicated events. Publish data definitions and anti-sybil methodology.

### R — Audited reserves
Only count assets legally owned or controlled for the stated purpose, independently verified, unencumbered where claimed, and subject to disclosed custody and redemption terms. Until reserves exist and are audited, this component must be marked **unavailable**, not assumed to be 100 or represented as backing. If unavailable, the index must be reported as incomplete; do not silently redistribute its 20% weight.

### S — Network security and activity
Use published measures such as independent node diversity, validator/miner concentration, protocol uptime, security incidents, audit findings, and resilience test results. Metrics must not reward raw machine count or hash rate without assessing concentration and attack cost.

### A — Global adoption
Use verifiable active users, independent merchants, geographic distribution, integrations, and sustained usage. Social followers, paid promotions, and token-holder count alone are not sufficient evidence of adoption.

## 4. Indicative reference value

If a separately approved baseline reference value `P_0` is established, an indicative analytical value can be calculated as:

`P_t = P_0 × (I_t / 100)`

This is a formula for a reference indicator only. It does not force exchanges or private sellers to trade at that value. It is not a redemption promise. A market price can differ materially.

No numerical `P_0` is set in this draft. A baseline date, unit, legal asset definition, and robust market data are required first.

## 5. Calculation frequency and data integrity

Proposed operational policy for research:
- Publish component observations, source identifiers, timestamps, calculation version, and confidence/status flags.
- Use multiple independent providers where possible; define source priority and outlier handling in advance.
- Mark stale, missing, disputed, or unavailable inputs clearly.
- Do not publish a complete index when a required component is unavailable; publish an incomplete status and explain the missing data.
- Use a delayed, versioned calculation process for public reporting; avoid making consensus-critical actions depend on a single external price feed.
- Keep an append-only history so anyone can reproduce previous values.

The exact update interval is not selected. Daily publication may be a reasonable initial research cadence, but it is not a finalized protocol rule.

## 6. Example calculation

Suppose, purely as an illustration, the seven component values are:
- D = 105
- G = 110
- M = 102
- U = 108
- R = 100
- S = 104
- A = 106

Then:

`I = 0.05(105) + 0.05(110) + 0.30(102) + 0.20(108) + 0.20(100) + 0.10(104) + 0.10(106) = 104.15`

The index is 104.15, or 4.15% above its baseline. If an illustrative `P_0` were 1,000 units, the formula would yield a reference indicator of 1,041.5 units. Neither number is a forecast or guaranteed market quote.

## 7. Critical limitations

1. **A 5% weight is not a 5% volatility cap.** The USD and gold components each contribute 5% of the composite formula; their own prices can move by more or less than 5%.
2. **The two reference assets can move differently.** Gold in IRR terms reflects both XAU/USD and USD/IRR. Including both separately can create overlapping exposure; this must be intentional and disclosed.
3. **A weighted index cannot stabilize a market by itself.** A stable price or redemption mechanism would require enforceable legal obligations, sufficient liquid reserves or collateral, reliable custody, market-making capacity, and stress-tested redemption arrangements.
4. **Reserves are not a slogan.** Do not count proposed, promised, borrowed, or unaudited assets as existing reserves.
5. **Subjective scores invite manipulation.** Utility, security, and adoption must be tied to objective, reproducible metrics and independent review.
6. **No fixed-value claim.** Do not market AHMCOIN as a stablecoin, gold-backed coin, rial-backed coin, or redeemable asset unless those facts are legally and operationally established.

## 8. Decisions still required

- Baseline date and baseline data sources for USD/IRR and XAU/USD.
- Whether the USD/IRR reference uses an official rate, a specified market rate, or a transparent multi-source benchmark.
- Exact sub-index formulas for M, U, R, S, and A.
- Treatment of missing data and reserve unavailability.
- Publication cadence, correction policy, and independent calculation audit.
- Whether this remains an informational index or becomes part of a legally enforceable asset/redemption structure.

## خلاصه فارسی

فرمول شاخص ترکیبی:

`I = ۵٪ دلار + ۵٪ طلا + ۳۰٪ عرضه‌وتقاضا + ۲۰٪ کاربرد + ۲۰٪ ذخایر + ۱۰٪ امنیت + ۱۰٪ پذیرش`

در محاسبه واقعی، هر عامل ابتدا به شاخصی با مبنای ۱۰۰ تبدیل می‌شود. سپس مجموع وزن‌دار آن‌ها، شاخص نهایی را می‌سازد.

**۵٪ وزن دلار و ۵٪ وزن طلا، سقف نوسان ۵٪ نیست.** این‌ها فقط وزن دو داده در فرمول‌اند. شاخص نیز به‌تنهایی قیمت بازار را کنترل نمی‌کند و پشتوانه یا امکان بازخرید ایجاد نمی‌کند.

تا زمانی که ذخایر واقعاً ایجاد و مستقل حسابرسی نشده‌اند، بخش ذخایر باید «ناموجود/تأییدنشده» اعلام شود و شاخص کامل گزارش نشود. این سند فعلاً فقط پیشنهاد پژوهشی است.

C-2026
