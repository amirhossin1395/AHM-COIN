# AHMCOIN — Advanced Islamic Economic & Tokenomics Framework

> **Document status:** Advanced design proposal / Draft v1.0  
> **Protocol status:** Not implemented. No live AHMCOIN network, reserve, oracle, market, redemption facility, or Sharia certification is established by this document.  
> **Baseline reference selected by project owner:** 14,000 toman per AHMCOIN (an initial analytical reference only; not a market quote or guaranteed redemption price).  
> **Copyright:** C-2026

## 1. Executive design principles

The AHMCOIN economy is intended to be a transparent network economy whose token rewards compensate verifiable services and whose treasury is governed with public accountability. It must not promise a fixed return, guaranteed appreciation, or risk-free income.

The design follows these principles for independent review:

1. Avoid riba-based lending, guaranteed interest, and fixed yield merely for holding or lending tokens.
2. Avoid maysir (gambling), lottery-like token rewards, deceptive speculation mechanics, and pay-to-win reward systems.
3. Reduce gharar through clear rules, disclosed fees, understandable contracts, and explicit risk statements.
4. Prohibit Ponzi/pyramid structures, wash trading, insider manipulation, undisclosed allocations, and false reserve claims.
5. Separate ownership of a token from ownership of a company, profit rights, debt claims, or redemption rights.
6. Reward useful, verifiable work and services rather than passive balance size alone.
7. Publish treasury accounts, issuance, validator concentration, reserve evidence, and governance decisions.
8. Do not claim that a design is halal or Sharia-certified until qualified independent scholars review the exact implementation and contracts.

This is a technical/economic proposal, not a fatwa, legal opinion, investment offer, or guarantee of value. Islamic finance scholars may disagree on some crypto, staking, slashing, and market structures. Obtain independent review before any public sale, fundraising, custody, or launch.

## 2. Token role and economic boundaries

**Proposed role:** AHMCOIN is the native utility and fee asset of AHM Coin Network. It may be used for network fees, protocol participation, and approved services if those services are actually implemented.

Unless separately established through enforceable legal documents, AHMCOIN does not represent:
- equity or ownership in a company;
- a claim on treasury assets or business profits;
- a debt owed by the project;
- a right to receive interest;
- a right to redeem at 14,000 toman or any other fixed price;
- ownership of gold, rial, or any other reserve asset.

No one should be told that buying or holding AHMCOIN guarantees profit.

## 3. Initial reference value: 14,000 toman

The project owner selected **14,000 toman per AHMCOIN** as the initial reference value, denoted by **P0**.

**P0 = 14,000 toman**

This is a baseline input for the proposed analytical valuation index only. It is not evidence that a market currently trades at that price, that the project holds reserves, or that anyone is obligated to buy back tokens at that price.

If the valuation index is complete and independently calculated:

**Pt = P0 × (It / 100)**

where **It** is the weighted index defined in the separate valuation-index specification. The resulting **Pt** is an indicative reference metric, not a guaranteed exchange price.

The index weights are:
- USD/IRR reference: 5%
- global gold reference (XAU/USD): 5%
- genuine market supply and demand: 30%
- actual utility: 20%
- independently audited reserves: 20%
- network security and activity: 10%
- verifiable adoption: 10%

**Important:** a 5% weight is not a 5% volatility limit. The index cannot hold the market price within a band by itself. The reserve component must remain unavailable until real assets exist, legal ownership/custody is established, and independent verification is published. Do not silently substitute a score for nonexistent reserves.

## 4. Monetary policy: open-ended supply, controlled issuance

The current project preference is no fixed maximum supply. The recommended compromise is **no hard lifetime cap, but a transparent and bounded issuance schedule**.

### 4.1 Proposed starting parameters

| Parameter | Initial design value | Status |
|---|---:|---|
| Target block interval | 60 seconds | Proposed |
| Initial block reward | 10 AHM | Proposed; simulation required |
| Miner share | 8 AHM (80%) | Proposed |
| Validator share | 2 AHM (20%) | Proposed |
| Maximum lifetime supply | No fixed cap | Project preference; risk review required |
| Halving | Not adopted | Revisit only through published governance |
| Annual issuance ceiling | To be calculated before testnet | Not yet selected |
| Emergency issuance | Disabled by default | Any exception requires public governance and review |

At 10 AHM per 60-second block, the theoretical issuance is 14,400 AHM/day and 5,256,000 AHM/year if every target block is produced. Actual issuance depends on accepted blocks and protocol rules.

### 4.2 Issuance safety rule

Do not deploy the 10 AHM reward on a public network until simulations measure:
- annual issuance as a percentage of circulating supply;
- miner/validator revenue versus electricity, hardware, and operating costs;
- security budget under low and high token prices;
- dilution borne by long-term holders;
- reward concentration and the risk of large operators controlling consensus.

Before mainnet, publish an annual issuance ceiling as a formula, not an arbitrary promise. A possible research constraint is to cap the annualized issuance rate relative to circulating supply and reduce block rewards gradually when the rate would exceed the approved ceiling. The exact percentage must be selected only after economic simulation and security analysis; this document does not invent a final rate.

Never change issuance retroactively or through a hidden administrator key. Any change must be versioned, announced in advance, approved through a transparent process, and activated at a clearly specified protocol height.

### 4.3 No discretionary printing

No founder, treasury officer, validator, or administrator may mint tokens outside the published consensus rules. There must be no hidden premine, secret mint key, or discretionary balance adjustment. If a launch allocation is ever proposed, disclose the amount, recipients/categories, vesting, lockups, and conflicts of interest before launch.

## 5. Mining and proof-of-work rewards

Mining rewards compensate valid computational work that contributes to the security of the chain.

Proposed reward split:
- 80% to the eligible block producer/mining side;
- 20% to the validator side, under the final consensus design.

Rules:
- No guaranteed daily income, minimum return, or fixed ROI.
- A reward is earned only for valid work accepted under consensus.
- Mining pools must disclose payout method, fees, custody arrangements, operator identity where legally required, and payout history.
- Pool operators must not promise profit or conceal variance.
- Hardware, electricity, cooling, taxes, and operating costs remain real risks.
- CPU/GPU and memory-hard algorithm choices require benchmark, decentralization, energy, and security testing before selection.

The 2% pool-fee proposal from the earlier economic draft is treated as a proposed service fee allocation: 1 percentage point to the network treasury and 1 percentage point to the development fund. The pool operator's role and any additional compensation must be explicitly specified; do not imply that the operator receives the same fee if the published split assigns all 2% elsewhere.

## 6. Validator participation and staking

Staked AHMCOIN is proposed as **risk-bearing collateral for performing validator duties**, not a deposit that earns interest merely because time passes.

Existing project choices retained as draft parameters:
- minimum stake: dynamic, determined by a published formula;
- stake-parameter review interval: 7 days;
- unbonding period: 14 days;
- validator reward: based on valid duties and measured performance;
- no passive guaranteed yield.

### 6.1 Reward calculation

Validator rewards should depend on objectively verified duties such as:
- timely participation in consensus;
- valid signatures and attestations;
- correct block validation;
- availability within protocol-defined tolerances;
- absence of provable equivocation or other defined misconduct.

The reward must not be a fixed percentage of the amount staked. A larger stake may be necessary as security collateral, but it should not automatically earn a proportional risk-free return.

### 6.2 Slashing and due process

Slashing must be limited to clearly defined, provable protocol violations that cause or threaten measurable network harm. The protocol must:
- distinguish deliberate misconduct from ordinary internet outages;
- define evidence and reproducible verification;
- provide a notice/appeal or challenge window where technically possible;
- limit penalties proportionately;
- prevent arbitrary confiscation by an administrator;
- publish every penalty and its reason.

A penalty must not be designed as a revenue source for the treasury. Any compensation for actual loss and the treatment of forfeited collateral require legal and independent Sharia review. Do not slash for mere price movements or inability to earn a reward.

### 6.3 Concentration controls

Dynamic minimum stake alone does not ensure decentralization. Research and test:
- per-validator voting-power caps or diminishing influence;
- delegation concentration limits;
- Sybil resistance;
- geographic and hosting diversity;
- transparent validator entry/exit;
- resistance to cartel formation and censorship.

A 14-day unbonding period is provisional and must be checked against finality, fraud-proof windows, and network attack scenarios.

## 7. Transaction fees

Retain the previously selected proposed split for collected network transaction fees:
- **70%** to validators that performed eligible network services;
- **30%** to the public network treasury.

The fee is intended as compensation for a real network service, not interest on staked capital. The user must see the estimated fee before signing. The protocol must publish:
- fee calculation and units;
- congestion/priority rules;
- minimum and maximum bounds, if any;
- exact allocation and payout timing;
- refund/reversal policy, if technically available;
- governance process for changing fees.

No fee should be hidden in an exchange rate or wallet interface.

## 8. Treasury architecture

The treasury should be a transparent protocol-controlled fund, not a private founder wallet.

### 8.1 Proposed accounting categories

1. Protocol security and maintenance.
2. Open-source development grants.
3. Independent security audits and bug bounties.
4. Infrastructure and public network services.
5. User education and documentation.
6. Legal, compliance, and independent Sharia review.
7. Community-approved public-benefit projects, only where lawful and consistent with the adopted policy.

These are accounting categories, not fixed percentage allocations. Do not allocate percentages until realistic operating budgets, revenue assumptions, and legal obligations are known.

### 8.2 Controls

- Multi-signature custody with geographically and operationally independent signers.
- No single person can move treasury assets.
- Public proposal with amount, purpose, recipient, milestones, conflicts, and expected outcome.
- Public vote and timelock for material spending.
- Separate approval and execution roles.
- Public transaction ledger and periodic reconciliations.
- Independent annual or more frequent audit once funds are material.
- Emergency spending ceiling, narrow scope, expiry, and post-event report.
- No undisclosed founder withdrawals or related-party payments.

A DAO vote is not automatically fair or Sharia-compliant. Quorum, vote buying, concentration, delegation, conflicts, and minority protections need explicit rules.

## 9. Development fund and pool fee accounting

The earlier proposal allocates the 2% mining-pool service fee as:
- 1 percentage point to the treasury;
- 1 percentage point to a development sub-fund.

The development fund should be a separately reported sub-ledger. Every grant must disclose:
- recipient and beneficial ownership where legally appropriate;
- deliverables and milestones;
- payment schedule;
- conflict-of-interest declarations;
- review/acceptance evidence;
- unspent balance and clawback terms for fraud or non-delivery.

No grant may promise token-price appreciation or be paid for wash trading, fake users, or fabricated network activity.

## 10. Islamic finance review framework

The following are design safeguards for expert review, not a declaration that all AHMCOIN activity is halal.

### 10.1 Prohibited product patterns in the proposed policy

- Guaranteed interest or fixed yield for lending/holding tokens.
- Loans that require an increase over principal as a condition of the loan.
- Lottery, betting, or chance-based token rewards.
- Ponzi/pyramid recruitment rewards.
- Deceptive marketing, guaranteed-profit claims, or undisclosed risks.
- Treasury spending on activities prohibited by the project's adopted and independently reviewed policy.
- Derivatives or leverage products until separately reviewed; default position is not to launch them.

### 10.2 Service contracts and exchange

Where AHMCOIN is paid for an actual service, the service, price, delivery, and parties' obligations must be clear. Exchanges must disclose asset, amount, settlement, fees, and risks. The permissibility of token trading and particular exchange structures requires qualified review; this document does not issue a ruling.

### 10.3 Zakat and charitable giving

Do not automatically deduct zakat from every wallet. Zakat obligations depend on the holder's circumstances, asset classification, ownership, period, nisab, and scholarly interpretation. Provide educational information and an optional donation mechanism only after independent review. Voluntary charity must be clearly distinguished from protocol fees and mandatory deductions.

### 10.4 Sharia governance

Before mainnet, appoint an independent qualified Islamic-finance review panel with:
- published qualifications and conflicts;
- access to source code, token flows, contracts, and treasury records;
- written opinions and scope limitations;
- periodic review after material upgrades;
- public reporting of unresolved differences.

Do not use the words “certified halal” unless a competent independent body has actually issued a valid certification covering the specific deployed system.

## 11. Fairness, user protection, and market integrity

- Publish token distribution, emissions, treasury balances, and large vesting schedules.
- Disclose insider allocations and lockups before any public distribution.
- Ban wash trading, spoofing, insider dealing, and false volume reporting in project-operated venues.
- Do not use artificial buy walls or treasury trades to create a misleading price.
- Publish risk disclosures in plain language.
- Separate project announcements from paid promotion.
- Provide wallet safety guidance and clear warnings about irreversible transactions.
- Never ask users to reveal seed phrases or private keys.
- Do not market the project to children as an investment or encourage minors to trade.

## 12. Oracle and valuation-index safeguards

The valuation index is informational in its first phase. It must not automatically mint/burn tokens, promise redemption, liquidate user collateral, or control consensus based on a single external API.

Oracle design requirements:
- multiple independent data providers for USD/IRR and XAU/USD;
- source timestamps, signatures where available, and provider identity;
- freshness windows and stale-data rejection;
- outlier detection and a documented aggregation method;
- quorum and disagreement thresholds;
- public versioned observations and correction history;
- fail-closed behavior: mark the index incomplete when critical inputs are missing;
- independent monitoring and adversarial tests.

The reserve weight remains unavailable until assets actually exist and have independently verified ownership, custody, encumbrances, and redemption terms. A published index is not proof of backing.

## 13. Governance and protocol changes

Proposed governance stages:
1. Public technical proposal with rationale, code changes, economic impact, risks, and alternatives.
2. Open review period and simulation report.
3. Conflict-of-interest disclosure.
4. Voting with published quorum and anti-concentration protections.
5. Timelock before activation.
6. Monitoring and post-activation review.
7. Emergency pause only for narrowly defined security incidents, with public reason, expiry, and independent review.

No founder or administrator should be able to silently change balances, issuance, treasury recipients, or validator rules. Emergency powers must be minimal, time-limited, and removable.

## 14. Stress tests required before testnet/mainnet

At minimum, simulate:
- token price down 90% and security budget collapse;
- sudden miner/validator exit;
- one entity gaining majority hash power or voting power;
- treasury signer compromise;
- oracle provider collusion and stale prices;
- market liquidity disappearing;
- large holder selling or borrowing against the token;
- fee spikes and denial-of-service traffic;
- prolonged network partition and chain reorganization;
- reserve custodian failure, if reserves are ever introduced;
- governance capture and vote buying;
- inflation under low adoption and high adoption.

Publish assumptions, code, test cases, and results. A passing simulation is not proof of safety; independent audits and testnet observation remain necessary.

## 15. Phased implementation plan

### Phase 0 — Research and review
- Freeze no economic parameters as final.
- Complete monetary simulations and security-budget model.
- Obtain independent Islamic-finance and legal opinions.
- Define token rights and distribution.
- Define oracle/index formulas and reserve policy.

### Phase 1 — Local simulation
- Implement issuance and fee calculators in a test harness.
- Simulate mining/validator rewards and concentration.
- Test treasury accounting and governance scenarios.
- No public sale, real-money deposits, or claims of backing.

### Phase 2 — Public testnet
- Use valueless test tokens.
- Publish validator rules, explorer data, and treasury simulation.
- Run adversarial tests and independent code review.
- Gather feedback and publish incident reports.

### Phase 3 — Independent audit and launch decision
- Security audit and remediation.
- Economic model review.
- Sharia review of the exact implementation and contracts.
- Legal assessment in each intended jurisdiction.
- Public disclosure of supply, allocations, fees, risks, and operational responsibilities.

### Phase 4 — Mainnet only if approved
- Deploy reproducible audited code.
- Activate only reviewed features.
- Monitor issuance, decentralization, treasury, and oracle quality.
- Publish periodic financial, security, and governance reports.

## 16. Parameters still open — do not silently assume

The following need simulation or an explicit project decision:
- annual issuance ceiling and reward-reduction formula;
- whether 10 AHM per block is economically sustainable;
- final PoW/PoS consensus and reward mechanics;
- dynamic minimum-stake formula;
- validator reward weighting and concentration safeguards;
- exact fee market and minimum/maximum fee rules;
- treasury spending categories and any percentage budgets;
- launch distribution, if any;
- baseline date and source methodology for the 14,000-toman reference;
- exact sub-index formulas and oracle quorum;
- whether reserves will exist at all, and the legal form/custody/redemption rules if they do.

## 17. Final status statement

This framework is an advanced proposal for AHMCOIN's future design. It does not mean that:
- AHMCOIN is currently a live blockchain or a tradable asset;
- 14,000 toman is a real or guaranteed market price;
- reserves or a redemption facility exist;
- the market price is stabilized or capped at 5% volatility;
- mining or staking is currently operational;
- the project has received a Sharia certificate, regulatory approval, or security audit.

**Project:** AHMCOIN  
**Document:** Advanced Islamic Economic & Tokenomics Framework  
**Version:** 1.0 — Draft  
**Copyright:** C-2026
