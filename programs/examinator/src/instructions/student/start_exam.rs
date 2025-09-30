use crate::state::*;
use crate::CustomError;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_attempt_id_hash: [u8; 32])]
pub struct StartStudentAttempt<'info> {
    #[account(
        init,
        payer = signer,
        space = StudentAttempt::LEN,
        seeds = [b"attempt", student_profile.key().as_ref(), exam_metadata.key().as_ref(), supabase_attempt_id_hash.as_ref()],
        bump
    )]
    pub student_attempt: Account<'info, StudentAttempt>,
    #[account(
        seeds = [b"student", signer.key().as_ref(), student_profile.supabase_id_hash.as_ref()],
        bump = student_profile.bump,
        constraint = student_profile.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub student_profile: Account<'info, StudentProfile>,
    #[account(
        seeds = [b"exam", exam_metadata.lecturer.as_ref(), exam_metadata.supabase_exam_id_hash.as_ref()],
        bump = exam_metadata.bump,
        constraint = exam_metadata.published @ CustomError::ExamNotPublished,
        constraint = Clock::get()?.unix_timestamp >= exam_metadata.start_ts @ CustomError::ExamNotStarted,
        constraint = Clock::get()?.unix_timestamp <= exam_metadata.end_ts @ CustomError::ExamEnded
    )]
    pub exam_metadata: Account<'info, ExamMetadata>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn start_student_attempt(
    ctx: Context<StartStudentAttempt>,
    supabase_attempt_id_hash: [u8; 32],
) -> Result<()> {
    let student_attempt = &mut ctx.accounts.student_attempt;
    student_attempt.student = ctx.accounts.student_profile.key();
    student_attempt.exam = ctx.accounts.exam_metadata.key();
    student_attempt.supabase_attempt_id_hash = supabase_attempt_id_hash;
    student_attempt.start_ts = Clock::get()?.unix_timestamp;
    student_attempt.status = AttemptStatus::InProgress;
    student_attempt.bump = ctx.bumps.student_attempt;
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
}
