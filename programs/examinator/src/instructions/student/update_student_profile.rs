use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_id_hash: [u8; 32])]
pub struct UpdateStudentProfile<'info> {
    #[account(
        mut,
        seeds = [b"student", signer.key().as_ref(), supabase_id_hash.as_ref()],
        bump = student_profile.bump,
        constraint = student_profile.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub student_profile: Account<'info, StudentProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn update_student_profile(
    ctx: Context<UpdateStudentProfile>,
    _supabase_id_hash: [u8; 32],
    new_supabase_id_hash: [u8; 32],
) -> Result<()> {
    let student_profile = &mut ctx.accounts.student_profile;
    student_profile.supabase_id_hash = new_supabase_id_hash;
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
}
