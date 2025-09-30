use anchor_lang::prelude::*;
#[error_code]
pub enum CustomError {
    #[msg("The provided Supabase ID hash is invalid.")]
    InvalidSupabaseIdHash,
    #[msg("Attempt is not in progress.")]
    AttemptNotInProgress,
    #[msg("Attempt has already been submitted.")]
    AttemptAlreadySubmitted,
    #[msg("Exam is not published.")]
    ExamNotPublished,
    #[msg("Exam has not started yet.")]
    ExamNotStarted,
    #[msg("Exam has already ended.")]
    ExamEnded,
    #[msg("Attempt not Graded.")]
    AttemptNotGraded,
}
