use anchor_lang::prelude::*;

declare_id!("EHwNoDHAhfrALxzaarHrnSRLD15W4Qx3aKuT978b9dDa");

#[program]
pub mod bonding_curve {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
