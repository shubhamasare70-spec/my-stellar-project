# Avatar NFT Smart Contract

## Table of Contents

- [Project Title](#avatar-nft-smart-contract)
- [Project Description](#project-description)
- [Project Vision](#project-vision)
- [Key Features](#key-features)
- [Future Scope](#future-scope)

---

## Project Description

The **Avatar NFT Smart Contract** is a blockchain-based application built on the Stellar network using the Soroban smart contract SDK. It enables users to mint, own, and transfer unique digital avatar collectibles as NFTs (Non-Fungible Tokens) — entirely on-chain.

Each avatar carries rich metadata including a name, rarity tier (Common, Rare, or Legendary), a level, an owner address, and a metadata URI pointing to off-chain artwork. The contract also tracks global collection statistics such as the total number of avatars minted and the breakdown by rarity, giving the community full transparency into the collection's composition.

---

## Project Vision

The vision behind this project is to create a simple, transparent, and gas-efficient foundation for avatar-based NFT collections on the Stellar blockchain. By leveraging Soroban's native storage and contract model, the goal is to demonstrate that NFT ownership, provenance, and transfer can be handled trustlessly without relying on centralised intermediaries.

This contract is designed to serve as a launchpad — whether for a gaming studio building in-game character NFTs, a brand creating limited-edition digital collectibles, or a developer exploring Soroban-based NFT primitives.

---

## Key Features

| Feature | Description |
|---|---|
| **NFT Minting** | Anyone can mint a new Avatar NFT by providing a name, rarity tier, owner address, and metadata URI. Each NFT receives a unique auto-incremented ID. |
| **Ownership Transfer** | Avatar NFTs can be transferred to a new owner. The avatar must be listed for transfer before the handoff can occur, preventing accidental or unauthorised transfers. |
| **On-Chain Metadata** | Each avatar stores its core attributes — ID, owner, name, rarity, level, and metadata URI — directly in Soroban instance storage for full on-chain verifiability. |
| **Collection Statistics** | A global stats object tracks the total number of minted avatars and breaks them down by rarity (Common, Rare, Legendary), giving collectors and creators real-time supply data. |
| **Rarity Tiers** | Three distinct rarity levels (Common, Rare, Legendary) are enforced at the contract level, ensuring rarity integrity across the collection. |

---

## Future Scope

- **Level-Up Mechanism** — Introduce an `upgrade_avatar` function that allows owners to increase their avatar's level by spending on-chain tokens or meeting certain criteria, adding RPG-style progression.
- **Marketplace Listing** — Expand the `is_listed` flag into a full marketplace integration, enabling buy/sell mechanics with a price field and escrow logic directly in the contract.
- **Trait System** — Add a `traits` map to each Avatar struct to support composable attributes (e.g. hat, weapon, background), enabling generative avatar collections like profile-picture (PFP) projects.
- **Access Control** — Introduce an admin/minter role so that only authorised addresses can mint new avatars, supporting curated or limited-edition drops.
- **Batch Minting** — Allow multiple avatars to be minted in a single transaction, reducing friction for large collection launches.
- **Event Emission** — Emit structured contract events on mint and transfer so that off-chain indexers and frontends can react to NFT activity in real time.
- **Cross-Contract Interoperability** — Expose a standardised interface so that external contracts (e.g. games, DAOs, marketplaces) can query avatar ownership and attributes directly on-chain.

---

## Deployed Contracts & Related Projects

- **Avatar NFT contract deployment (example)**: CDL4C56QIH76AZDZN5YIK2Q6Q5KQREYX4HIZSTNSSCFQS3WTW7PHFLW3

- **Anonymous Feedback dApp (included in repo)**: This repository also contains an "Anonymous Feedback" Soroban smart contract and frontend integration.

   - Deployed anonymous-feedback contract: `CBHLCEAS7RULUOMVBH2C7C5PMXMBWJSNYBE3S5W2U5GWIGXICJ4RMVHG`
   - Explorer: https://lab.stellar.org/r/testnet/contract/CBHLCEAS7RULUOMVBH2C7C5PMXMBWJSNYBE3S5W2U5GWIGXICJ4RMVHG

### Anonymous Feedback dApp summary

- Smartcontract language: Rust + Soroban-SDK
- Wallet integration: Freighter
- Frontend: React + TailwindCSS
- Interaction helper: `src/components/Soroban.js`

### Notes / Issues

- If you see `undefined` when calling `fetch_feedback()` from the frontend, verify the interaction code in `src/components/Soroban.js` and that the contract address and network match the deployed contract on the explorer.

---

## Development

Install Node and dependencies, then run the React development server:

```powershell
npm install
npm start
```

