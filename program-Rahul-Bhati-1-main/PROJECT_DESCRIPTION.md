# Project Description

**Deployed Frontend URL:** [TODO: Link to your deployed frontend]

**Solana Program ID:** H3Ksfne1kwnxp1tvc6Fi3xWjpzDiNgSn4BB3JodoAV2A

---

## Project Overview

### Description  
This decentralized application (dApp) built on the Solana blockchain allows users to create and manage secure vaults for their SPL tokens. The vaults enable users to deposit tokens, lock/unlock assets for security, withdraw tokens, and transfer vault ownership. It integrates an Anchor smart contract backend with a React/Vite frontend, providing a seamless and secure experience for asset management on-chain.

### Key Features  
- **Create Vaults:** Initialize vaults with custom names and descriptions stored on-chain.  
- **Deposit Tokens:** Deposit SPL tokens safely into vault token accounts.  
- **Lock/Unlock Vaults:** Secure assets by locking vaults and enable withdrawals by unlocking them.  
- **Withdraw Tokens:** Withdraw partial or full amounts from vaults.  
- **Transfer Ownership:** Transfer vault ownership to another wallet securely.  
- **View Vaults:** Browse user-specific vaults and monitor balances and status.

### How to Use the dApp  
1. **Connect Wallet:** Connect your Solana wallet via Phantom or similar.  
2. **Create Vault:** Use the form to name and describe a new vault.  
3. **Deposit Assets:** Deposit SPL tokens from your wallet to a vault.  
4. **Lock/Unlock Vault:** Lock vaults for security or unlock to allow withdrawals.  
5. **Withdraw Tokens:** Withdraw tokens as needed.  
6. **Transfer Ownership:** Securely transfer vault ownership to another user.  
7. **Manage Vaults:** View vault details, lock status, and history.

---

## Program Architecture

### PDA Usage  
Program Derived Addresses (PDAs) are used to create deterministic on-chain accounts without private keys.

- **UserState PDA:** Seeds = `["user_state", user_pubkey]` — tracks per-user vault counts.  
- **VaultState PDA:** Seeds = `["vault_state", user_pubkey, vault_id]` — uniquely identifies each vault.

### Program Instructions  
- **initialize:** Create a vault with name and description; increments vault count.  
- **deposit:** Deposit SPL tokens into a vault.  
- **withdraw:** Withdraw tokens from a vault.  
- **lock:** Lock a vault to restrict withdrawals.  
- **unlock:** Unlock a vault to allow withdrawals.  
- **transfer:** Transfer vault ownership and update state accordingly.

### Account Structures

```
#[account]
pub struct UserState {
    pub owner: Pubkey,
    pub vault_count: u64,
}

#[account]
pub struct VaultState {
    pub vault_id: u64,
    pub owner: Pubkey,
    pub is_locked: bool,
    pub created_at: i64,
    pub name: String,
    pub description: String,
}
```


- `UserState` tracks the vault count per user.  
- `VaultState` stores vault metadata and status.

---

## Testing

### Test Coverage  

**Happy Path:**  
- Vault initialization with valid parameters.  
- Deposit and withdrawal operations with balance verification.  
- Locking and unlocking vaults with state checks.  
- Ownership transfer validation.

**Unhappy Path:**  
- Vault creation with invalid names or descriptions.  
- Withdraw attempts when vault is locked.  
- Invalid deposit or withdraw amounts.

### Running Tests  


Tests cover key on-chain program logic and frontend interaction flows.

---

## Additional Notes for Evaluators

- The dApp integrates advanced PDAs for secure and deterministic account handling.  
- Designed for devnet deployment with extensibility for mainnet in future.  
- Frontend uses React/Vite and React Query for efficient state and blockchain interaction.  
- Error handling via toast messages improves user feedback.

---

