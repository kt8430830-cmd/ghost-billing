use anchor_lang::prelude::*;
use anchor_lang::solana_program::system_instruction;

declare_id!("96kGUmfU5KGcqQKN9zAL64J8fht6QESCrXWQyuxfuWNK");

#[program]
pub mod ghost_billing {
    use super::*;

    pub fn initialize_subscription(ctx: Context<Initialize>, amount: u64, cycle: i64) -> Result<()> {
        let sub = &mut ctx.accounts.subscription;
        sub.subscriber = ctx.accounts.subscriber.key();
        sub.provider = ctx.accounts.provider.key();
        sub.amount = amount;
        sub.billing_cycle = cycle;
        sub.last_collected = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn collect_payment(ctx: Context<Collect>) -> Result<()> {
        let sub = &mut ctx.accounts.subscription;
        let now = Clock::get()?.unix_timestamp;
        
        require!(now >= sub.last_collected + sub.billing_cycle, ErrorCode::CycleNotPassed);

        let ix = system_instruction::transfer(&sub.subscriber, &sub.provider, sub.amount);
        anchor_lang::solana_program::program::invoke(&ix, &[
            ctx.accounts.subscriber_account.to_account_info(),
            ctx.accounts.provider_account.to_account_info(),
        ])?;

        sub.last_collected = now;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = subscriber, space = 8 + 32 + 32 + 8 + 8 + 8)]
    pub subscription: Account<'info, SubscriptionState>,
    #[account(mut)]
    pub subscriber: Signer<'info>,
    /// CHECK: Target address
    pub provider: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Collect<'info> {
    #[account(mut, has_one = provider, has_one = subscriber)]
    pub subscription: Account<'info, SubscriptionState>,
    #[account(mut)]
    /// CHECK: Source
    pub subscriber_account: AccountInfo<'info>,
    #[account(mut)]
    /// CHECK: Destination
    pub provider_account: AccountInfo<'info>,
    pub provider: Signer<'info>,
    pub subscriber: AccountInfo<'info>,
}

#[account]
pub struct SubscriptionState {
    pub subscriber: Pubkey,
    pub provider: Pubkey,
    pub amount: u64,
    pub billing_cycle: i64,
    pub last_collected: i64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("The billing cycle has not yet passed.")]
    CycleNotPassed,
}
