use anchor_lang::prelude::*;

declare_id!("7CC25VrMhL99JHAopznZ8jYx7zandWbQATxmhRnsjE24");

//PDA= function(seeds+program_id+bump)

// ========== THE PROGRAM ==========
#[program]
pub mod message_board {
    use super::*;
    
    // Instruction: Create a PDA
    pub fn create_pda(ctx: Context<CreatePda>) -> Result<()> {
        let my_pda = &mut ctx.accounts.my_pda;
        my_pda.data = 42;  // Store some data
        my_pda.bump = ctx.bumps.my_pda;  // Store the bump
        Ok(())
    }
}

// ========== ACCOUNTS CONTEXT ==========
// This defines WHAT ACCOUNTS the instruction needs
#[derive(Accounts)]
pub struct CreatePda<'info> {
    // The PDA account with constraints
    #[account(
        init,                                    // Create it
        payer = user,                            // User pays
        space = 8 + 8 + 1,                       // 8 (discriminator) + 8 (u64) + 1 (u8)
        seeds = [b"my-pda", user.key().as_ref()], // PDA seeds
        bump                                     // Find the bump
    )]
    pub my_pda: Account<'info, MyPdaAccount>,
    
    #[account(mut)]
    pub user: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

// ========== DATA STRUCTURE ==========
// This defines WHAT DATA is stored in the PDA
#[account]
pub struct MyPdaAccount {
    pub data: u64,   // 8 bytes - just a number
    pub bump: u8,    // 1 byte - the PDA bump
}

