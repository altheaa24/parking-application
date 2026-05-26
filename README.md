# ParkTrust IoT Network

An automated, decentralized parking gate synchronization mechanism built using Soroban smart contracts.

## Problem & Solution
Independent parking garage operators in Manila experience significant cash leakages from attendants omitting transaction check-ins. This platform bypasses human points of failure entirely by forcing entry authorization through a dynamic cryptographic ticket signed directly by user wallets and logged securely on the Stellar network.

## Project Framework Timeline
* **Phase 1:** Core Soroban contract validation (Current Baseline)
* **Phase 2:** Local Node interface to hardware microcontrollers (GPIO gate controllers)
* **Phase 3:** Full web user interface layout implementation

## Stellar Features Used
* **Soroban Smart Contracts:** Securely tracks parking check-ins using native ledger timestamps.
* **Account Authorization Framework (`require_auth`):** Enforces cryptographic proof of identity upon every ticket scan.

## Prerequisites
* Rust toolchain target `wasm32-unknown-unknown`
* Soroban CLI / Stellar CLI

## Deployed Contracts
-- CC6AD7L2SNO3WWIUTQCJ2JY35KN2J6NWG3YQ34JLWDZNOWFMYTHTHKXU
-- https://stellar.expert/explorer/testnet/tx/386bff55baa5f5872e4e601063a1df3116cc890459b73264b484a9aa9c410757

![parking-application](123.png)





