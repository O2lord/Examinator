use crate::state::*;
use crate::CustomError;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_id_hash: [u8; 32])]
pub struct CreateStudentProfile<'info> {
    #[account(
        init,
        payer = signer,
        space = StudentProfile::LEN,
        seeds = [b"student", signer.key().as_ref(), supabase_id_hash.as_ref()],
        bump
    )]
    pub student_profile: Account<'info, StudentProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn create_student_profile(
    ctx: Context<CreateStudentProfile>,
    supabase_id_hash: [u8; 32],
) -> Result<()> {
    let student_profile = &mut ctx.accounts.student_profile;
    student_profile.authority = ctx.accounts.signer.key();
    student_profile.supabase_id_hash = supabase_id_hash;
    student_profile.bump = ctx.bumps.student_profile;
    Ok(())
}
