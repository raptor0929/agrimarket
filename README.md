# 🌱 AgriMarket

## Problem

Smallholder agave farmers in Mexico face structural disadvantages in the way they sell their production.
Agave requires a 6–8 year cultivation cycle, meaning farmers invest years of labor and capital before generating revenue. However, when harvest time arrives, they often:
Receive delayed payments, sometimes weeks or months after delivery.
Accept unfair prices dictated by intermediaries due to lack of transparent market access.
Face abusive or informal agreements with little legal or financial protection.
Operate largely in cash-based transactions, increasing insecurity and limiting access to financial services.


Because there is no trusted, transparent, and efficient marketplace connecting farmers directly to buyers, value is captured by intermediaries rather than producers.
This raises a fundamental question:
Can we create a secure, transparent marketplace that allows farmers to sell directly, get paid faster, and access capital without relying on abusive intermediaries?

## Value Proposition

AgriMarket is a decentralized P2P marketplace designed specifically for Mexican agave farmers and buyers.

It enables:
- Direct farmer-to-buyer transactions without intermediaries.
- Smart contract-secured escrows, ensuring payment is locked before delivery and released upon verification.
- Faster payments (hours instead of weeks) through automated settlement.
- Transparent pricing, reducing abuse and asymmetric negotiation.
- Smartphone-accessible interfaces adapted to rural adoption levels (60–70% penetration).


Unlike generic agritech platforms, AgroHub focuses on agave-specific logistics and delivery verification
The expected impact:
- 15–25% income uplift through better price discovery
- Reduced payment delays
- Improved access to financial services
- Lower exposure to informal cash risk

## Target Markets

- Smallholder agave farmers
- Independent mezcal producers
- Emerging Tequila Growers
- Cooperatives of Marginalized Farmers
- Agave & Mezcal logistics companies

## Competitor landscape

- AgriDex
- AgroToken
- Grow United
- Agro Pro

## Deployed program in Devnet

[GvhFRt3x5Ry8mDohh1w3Kn4fkKsgD7Y9pfM9ntpZZGFM](https://solscan.io/account/GvhFRt3x5Ry8mDohh1w3Kn4fkKsgD7Y9pfM9ntpZZGFM?cluster=devnet)

## Quickstart

### 1. Start Surfpool (local validator + deployment on recompile)
```console
$ surfpool start --watch
```

### 2. Run tests (use Surfpool’s validator; skip local validator and deploy)
In another terminal:
```console
$ anchor test --skip-local-validator --skip-deploy
```

### List runbooks
```console
$ surfpool ls
Name                                    Description
deployment                              Deploy programs
```

### Run a runbook manually
```console
$ surfpool run deployment
```
