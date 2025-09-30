use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_attempt_id_hash: [u8; 32])]
pub struct FinalizeStudentScore<'info> {
    #[account(
        mut,
        seeds = [b"attempt", student.key().as_ref(), exam.key().as_ref(), supabase_attempt_id_hash.as_ref()],
        bump = student_attempt.bump,
        has_one = student, 
        has_one = exam 
    )]
    pub student_attempt: Account<'info, StudentAttempt>,
    #[account(
        seeds = [b"student", student.authority.as_ref(), student.supabase_id_hash.as_ref()],
        bump = student.bump,
    )]
    pub student: Account<'info, StudentProfile>, 
    #[account(
        seeds = [b"exam", lecturer.key().as_ref(), exam.supabase_exam_id_hash.as_ref()],
        bump = exam.bump,
        has_one = lecturer 
    )]
    pub exam: Account<'info, ExamMetadata>, 
    #[account(
        seeds = [b"lecturer", signer.key().as_ref(), lecturer.supabase_id_hash.as_ref()],
        bump = lecturer.bump,
        constraint = lecturer.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer: Account<'info, LecturerProfile>, 
    #[account(mut)]
    pub signer: Signer<'info>, 
}


pub fn finalize_student_score(
    ctx: Context<FinalizeStudentScore>,
    _supabase_attempt_id_hash: [u8; 32],
    final_score: u64,
    max_possible_score: u64,
) -> Result<()> {
    let student_attempt = &mut ctx.accounts.student_attempt;
    student_attempt.final_score = Some(final_score);
    student_attempt.max_possible_score = Some(max_possible_score);

    
    
    student_attempt.status = if student_attempt.status == AttemptStatus::RemarkRequested {
        AttemptStatus::RemarkApproved
    } else {
        AttemptStatus::Graded
    };

    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
}
