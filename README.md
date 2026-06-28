# freelance_escrow

## Project Title

**freelance_escrow**

## Project Description

`freelance_escrow` is a Soroban smart contract that helps clients and freelancers manage milestone-based payments through an on-chain escrow workflow.

Today, freelance work often depends on trust. A client may worry that a freelancer will not deliver after receiving payment, while a freelancer may worry that the client will refuse to pay after the work is completed. This problem becomes even harder in cross-border freelance work, where bank transfers are slow, expensive, and difficult to dispute.

This dApp moves the freelance payment workflow on-chain. A client creates a milestone, locks payment into the escrow contract, and releases the funds only when the milestone is approved. If there is a disagreement, either the client or freelancer can open a dispute, and the platform admin can resolve it transparently.

## Project Vision

The vision of `freelance_escrow` is to make freelance payments safer, faster, and more transparent for global workers.

Instead of relying on private messages, manual invoices, or delayed bank transfers, clients and freelancers can use Stellar to lock funds, track milestone status, and release payments through a verifiable smart contract.

In the long term, this project can become a cross-border freelance payment layer for remote workers, agencies, creators, and small businesses.

## Key Features

### Milestone creation

A client can create a payment milestone for a freelancer.

Each milestone includes:

* Client address
* Freelancer address
* Milestone title
* Payment amount
* Due ledger
* Current status

### On-chain escrow

When a milestone is created, the payment is transferred from the client into the contract.

This protects the freelancer because the funds are already locked before work starts.

### Client approval

When the work is completed, the client can approve the milestone.

Once approved, the contract releases the escrowed funds directly to the freelancer.

### Client cancellation

If the milestone is still pending, the client can cancel it and receive the funds back.

This is useful when the work has not started or both parties agree to stop the task.

### Dispute flow

Either the client or freelancer can open a dispute while the milestone is pending.

The dispute reason is saved on-chain so the case has a transparent record.

### Admin resolution

The platform admin can resolve a disputed milestone.

The admin can either:

* Release the funds to the freelancer
* Refund the funds to the client

### Public analytics

The contract exposes public read functions for:

* Total milestones
* Total locked funds
* Total released funds
* Full milestone records

These values can be used by dashboards, reporting tools, or platform analytics.

## Contract

* **Network:** Stellar Testnet
* **Contract ID:** `<PASTE_CONTRACT_ID_AFTER_DEPLOY>`
* **Transaction:** `<PASTE_EXPLORER_TRANSACTION_AFTER_DEPLOY>`
* **Scope:** Finance dApp / Payment Application
* **Smart Contract:** `contracts/freelance_escrow/src/lib.rs`
* **Built with:** Soroban SDK 25, Rust, Stellar Testnet

## Functions Exposed

### Admin functions

```rust
initialize(admin: Address, payment_token: Address)
```

Initializes the contract with the platform admin and payment token.

```rust
update_admin(new_admin: Address)
```

Transfers admin control to a new address.

```rust
resolve_dispute(
    milestone_id: u32,
    release_to_freelancer: bool,
    note: String
)
```

Resolves a disputed milestone and sends the escrowed funds either to the freelancer or back to the client.

### Client functions

```rust
create_milestone(
    client: Address,
    freelancer: Address,
    title: String,
    amount: i128,
    due_ledger: u32
)
```

Creates a new milestone and locks the payment inside the escrow contract.

```rust
approve_milestone(milestone_id: u32)
```

Approves the milestone and releases payment to the freelancer.

```rust
cancel_milestone(milestone_id: u32, reason: String)
```

Cancels a pending milestone and refunds the client.

### Shared functions

```rust
open_dispute(
    caller: Address,
    milestone_id: u32,
    reason: String
)
```

Allows either the client or freelancer to open a dispute for a pending milestone.

### Read functions

```rust
get_admin()
```

Returns the current admin address.

```rust
get_payment_token()
```

Returns the token contract used for escrow payments.

```rust
get_milestone(milestone_id: u32)
```

Returns the full milestone record.

```rust
get_total_milestones()
```

Returns the total number of milestones created.

```rust
get_total_locked()
```

Returns the total amount currently locked in escrow.

```rust
get_total_released()
```

Returns the total amount released to freelancers.

## How It Works

1. The platform admin initializes the contract.
2. A client creates a milestone for a freelancer.
3. The client’s payment is transferred into the escrow contract.
4. The freelancer completes the work.
5. The client approves the milestone.
6. The contract releases the payment to the freelancer.
7. If there is a disagreement, either party can open a dispute.
8. The admin resolves the dispute and directs the funds to the correct party.

## Example User Flow

### 1. Client creates a milestone

The client creates a milestone such as:

* Title: `Landing page design`
* Freelancer: freelancer wallet address
* Amount: `10 XLM`
* Due ledger: future ledger number

The payment is locked inside the escrow contract.

### 2. Freelancer completes the work

The freelancer delivers the agreed work off-chain.

### 3. Client approves

The client calls `approve_milestone`.

The contract releases the locked payment to the freelancer.

### 4. Dispute case

If there is a disagreement, either party can call `open_dispute`.

The admin reviews the situation and calls `resolve_dispute`.

## Problem

Freelance payments are often risky because one side must trust the other.

Clients may fear paying before delivery, while freelancers may fear completing work without being paid. Traditional cross-border payments also create delays, high fees, and poor transparency.

## Solution

`freelance_escrow` provides an on-chain escrow contract where payment is locked before work starts and released only after approval.

This reduces trust issues and creates a transparent payment record for both sides.

## Why Stellar

Stellar is a strong fit for freelance payments because it supports fast, low-cost transactions and tokenized assets.

For global freelancers, Stellar can reduce cross-border payment delays and make milestone-based payments more practical. The same contract can later support USDC or other Stellar-based stablecoins for real-world settlement.

## Target Users

* Freelancers
* Remote workers
* Design and software agencies
* Startup founders hiring contractors
* Cross-border service providers
* Creator economy platforms
* Freelance marketplaces

## Live Demo

* **Network:** Stellar Testnet
* **Contract ID:** `CAIHQVSANXHK3465XO3MJXTU43OZSXAEN7VFLHPNNEFQZ5KV6ZFCMJBU`
* **Explorer Transaction:** `https://stellar.expert/explorer/testnet/tx/fec79d410448480163718b33073528dd95c2a19bc645ba649804a580769d5636`

## Build and Deploy

Use these commands in Soroban Studio:

```bash
stellar network use testnet
```

```bash
stellar keys generate deployer --fund
```

```bash
stellar contract build --package freelance_escrow
```

```bash
stellar contract deploy --source-account deployer --network testnet --alias freelance_escrow --wasm /app/target/wasm32v1-none/release/freelance_escrow.wasm
```

If the `deployer` key already exists, you do not need to generate it again. You can check it with:

```bash
stellar keys address deployer
```

## Future Scope

### Stablecoin escrow

Support USDC escrow so freelancers can receive stable-value payments instead of testnet XLM.

### Multi-milestone contracts

Allow one freelance contract to contain multiple milestones under the same client-freelancer agreement.

### Partial release

Allow the client to release part of the escrowed amount instead of the full milestone amount.

### Reputation system

Track successful milestones and disputes to build transparent freelancer and client reputation scores.

### Automated deadlines

Allow automatic refund or dispute escalation if a milestone passes its due ledger.

### Marketplace frontend

Build a Freighter-connected web app where clients can create milestones, freelancers can track work, and both parties can manage escrow payments.

### Invoice attachment layer

Store invoice hashes or delivery proof references so each milestone can be linked to off-chain documents without exposing private files.

## Profile

* **Name:** uyên hoàng
* **Project:** freelance_escrow
* **Category:** Finance dApp / Payment Application
* **Built with:** Soroban SDK 25, Rust, Stellar Testnet
