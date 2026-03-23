use anchor_lang::prelude::*;

declare_id!("6HcojYrwcrpLkwxtYD6usnN3MxxuPsATewmqk2zNghVp");

#[program]
pub mod expense_tracker {
    use super::*;

    pub fn initialize_expense(ctx: Context<InitializeExpense>,
                              id: u64,
                              merchant_name: String,
                              amount: u64,) -> Result<()> {
        
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct InitializeExpense<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + 8 + 32 (4 + 12) + 8 + 1,
        seeds = [b"expense", authority.key().as_ref(), id.to_le_bytes().as_ref()],
        bump
    )]
    pub expense_account: Account<'info, ExpenseAccount>,

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(Default)]
pub struct ExpenseAccount {

    pub id: u64,
    pub owner: PubKey,
    pub merchant_name: String,
    pub amount: u64,
}
