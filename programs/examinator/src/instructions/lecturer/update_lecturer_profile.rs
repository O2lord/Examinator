use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_id_hash: [u8; 32])]
pub struct UpdateLecturerProfile<'info> {
    #[account(
        mut,
        seeds = [b"lecturer", signer.key().as_ref(), supabase_id_hash.as_ref()],
        bump = lecturer_profile.bump,
        constraint = lecturer_profile.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer_profile: Account<'info, LecturerProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn update_lecturer_profile(
    ctx: Context<UpdateLecturerProfile>,
    _supabase_id_hash: [u8; 32],
    new_supabase_id_hash: [u8; 32],
) -> Result<()> {
    let lecturer_profile = &mut ctx.accounts.lecturer_profile;
    lecturer_profile.supabase_id_hash = new_supabase_id_hash;
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
}
