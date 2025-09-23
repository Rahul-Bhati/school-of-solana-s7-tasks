//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;


#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, address = vault.vault_authority)]
    pub vault_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, Vault>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &ctx.accounts.vault;

    if vault.locked {
        return err!(VaultError::VaultLocked);
    }
    // This will automatically fail if not enough due to subtraction panic, but we explicit:
    let vault_balance = ctx.accounts.vault.to_account_info().lamports();
    if vault_balance < amount {
        return err!(VaultError::InsufficientBalance);
    }

    // Move lamports (direct lamport mutation since vault is a program-owned account)
    let vault_acct = ctx.accounts.vault.to_account_info();
    let authority_acct = ctx.accounts.vault_authority.to_account_info();
    **vault_acct.try_borrow_mut_lamports()? -= amount;
    **authority_acct.try_borrow_mut_lamports()? += amount;

    emit!(WithdrawEvent {
        amount,
        vault_authority: ctx.accounts.vault_authority.key(),
        vault: ctx.accounts.vault.key(),
    });

    Ok(())
}
