use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_id_hash: [u8; 32])]
pub struct CreateLecturerProfile<'info> {
    #[account(
        init,
        payer = signer,
        space = LecturerProfile::LEN,
        seeds = [b"lecturer", signer.key().as_ref(), supabase_id_hash.as_ref()],
        bump
    )]
    pub lecturer_profile: Account<'info, LecturerProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn create_lecturer_profile(
    ctx: Context<CreateLecturerProfile>,
    supabase_id_hash: [u8; 32],
) -> Result<()> {
    let lecturer_profile = &mut ctx.accounts.lecturer_profile;
    lecturer_profile.authority = ctx.accounts.signer.key();
    lecturer_profile.supabase_id_hash = supabase_id_hash;
    lecturer_profile.bump = ctx.bumps.lecturer_profile;
    Ok(())
}
