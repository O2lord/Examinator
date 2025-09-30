use crate::state::*;
use crate::CustomError;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_attempt_id_hash: [u8; 32])]
pub struct SubmitStudentAnswers<'info> {
    #[account(
        mut,
        seeds = [b"attempt", student.key().as_ref(), exam.key().as_ref(), supabase_attempt_id_hash.as_ref()],
        bump = student_attempt.bump,
        has_one = student,
        has_one = exam,
        constraint = student_attempt.status == AttemptStatus::InProgress @ CustomError::AttemptNotInProgress,
        constraint = Clock::get()?.unix_timestamp <= exam.end_ts @ CustomError::ExamEnded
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

pub fn submit_student_answers(
    ctx: Context<SubmitStudentAnswers>,
    _supabase_attempt_id_hash: [u8; 32],
    answers_hash: [u8; 32],
) -> Result<()> {
    let student_attempt = &mut ctx.accounts.student_attempt;
    student_attempt.submit_ts = Some(Clock::get()?.unix_timestamp);
    student_attempt.answers_hash = Some(answers_hash);
    student_attempt.status = AttemptStatus::Submitted;
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
}
