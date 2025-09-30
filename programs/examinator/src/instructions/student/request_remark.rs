use crate::state::*;
use crate::CustomError;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_attempt_id_hash: [u8; 32])]
pub struct RequestRemark<'info> {
    #[account(
        mut,
        seeds = [b"attempt", student.key().as_ref(), exam.key().as_ref(), supabase_attempt_id_hash.as_ref()],
        bump = student_attempt.bump,
        has_one = student,
        has_one = exam,
        constraint = student_attempt.status == AttemptStatus::Graded || student_attempt.status == AttemptStatus::Submitted @ CustomError::AttemptNotGraded,

    )]
    pub student_attempt: Account<'info, StudentAttempt>,
    #[account(
        seeds = [b"student", signer.key().as_ref(), student.supabase_id_hash.as_ref()],
        bump = student.bump,
        constraint = student.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub student: Account<'info, StudentProfile>,
    #[account(
        seeds = [b"exam", exam.lecturer.as_ref(), exam.supabase_exam_id_hash.as_ref()],
        bump = exam.bump,
    )]
    pub exam: Account<'info, ExamMetadata>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn request_remark(
    ctx: Context<RequestRemark>,
    _supabase_attempt_id_hash: [u8; 32],
    reason_hash: [u8; 32],
) -> Result<()> {
    let student_attempt = &mut ctx.accounts.student_attempt;
    student_attempt.status = AttemptStatus::RemarkRequested;
    student_attempt.remark_reason_hash = Some(reason_hash);

    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
}
