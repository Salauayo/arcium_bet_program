use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWxTWqkZK8YB7h7k8K3Z7u9yZx3E");

#[account]
pub struct Market {
    pub question: String,  // Prediction text
    pub deadline: i64,     // Betting closes
    pub resolved: bool,    // Has market been finalized?
    pub outcome: bool,     // Winning choice: true = YES, false = NO
    pub total_yes: u64,    // YES pool
    pub total_no: u64,     // NO pool
}

#[program]
pub mod arcium_bet_program {
    use super::*;

    pub fn create_market(ctx: Context<CreateMarket>, question: String) -> Result<()> {
        let market = &mut ctx.accounts.market;
        let clock = Clock::get()?;
        market.question = question;
        market.deadline = clock.unix_timestamp + 72 * 60 * 60; // 72h
        market.resolved = false;
        market.outcome = false;
        market.total_yes = 0;
        market.total_no = 0;
        Ok(())
    }

    pub fn place_bet(ctx: Context<PlaceBet>, amount: u64, prediction: bool) -> Result<()> {
        let market = &mut ctx.accounts.market;
        let clock = Clock::get()?;

        require!(clock.unix_timestamp < market.deadline, BetError::MarketClosed);
        require!(amount >= 10_000_000, BetError::StakeTooSmall);   // 0.01 SOL
        require!(amount <= 100_000_000, BetError::StakeTooLarge); // 0.1 SOL

        if prediction {
            market.total_yes += amount;
        } else {
            market.total_no += amount;
        }

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(init, payer = user, space = 8 + 512)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub user: Signer<'info>,
}

#[error_code]
pub enum BetError {
    #[msg("Stake below minimum (0.01 SOL)")]
    StakeTooSmall,
    #[msg("Stake above maximum (0.1 SOL)")]
    StakeTooLarge,
    #[msg("Market is closed")]
    MarketClosed,
}
