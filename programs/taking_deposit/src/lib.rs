use anchor_lang::prelude::*;

declare_id!("CXYCDp8QPaqxRTav5aC8fAo4vjeW9c37bLvAWp5T8EkQ");

#[program]
pub mod taking_deposit {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
