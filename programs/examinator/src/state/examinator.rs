use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum AttemptStatus {
    InProgress,
    Submitted,
    Graded,
    RemarkRequested,
    RemarkApproved,
}

impl Default for AttemptStatus {
    fn default() -> Self {
        AttemptStatus::InProgress
    }
}

impl AttemptStatus {
    pub const LEN: usize = 1 + 0;
}

#[account]
#[derive(Default)]
pub struct LecturerProfile {
    pub authority: Pubkey,
    pub supabase_id_hash: [u8; 32],
    pub bump: u8,
}

impl LecturerProfile {
    pub const LEN: usize = 8 + 32 + 32 + 1;
}

#[account]
#[derive(Default)]
pub struct StudentProfile {
    pub authority: Pubkey,
    pub supabase_id_hash: [u8; 32],
    pub bump: u8,
}

impl StudentProfile {
    pub const LEN: usize = 8 + 32 + 32 + 1;
}

#[account]
#[derive(Default)]
pub struct QuestionMetadata {
    pub lecturer: Pubkey,
    pub supabase_question_id_hash: [u8; 32],
    pub content_hash: [u8; 32],
    pub course_code_hash: [u8; 32],
    pub bump: u8,
}

impl QuestionMetadata {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 32 + 1;
}

#[account]
#[derive(Default)]
pub struct ExamMetadata {
    pub lecturer: Pubkey,
    pub supabase_exam_id_hash: [u8; 32],
    pub config_hash: [u8; 32],
    pub start_ts: i64,
    pub end_ts: i64,
    pub published: bool,
    pub bump: u8,
}

impl ExamMetadata {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 8 + 8 + 1 + 1;
}

#[account]
pub struct StudentAttempt {
    pub student: Pubkey,
    pub exam: Pubkey,
    pub supabase_attempt_id_hash: [u8; 32],
    pub start_ts: i64,
    pub submit_ts: Option<i64>,
    pub answers_hash: Option<[u8; 32]>,
    pub final_score: Option<u64>,
    pub max_possible_score: Option<u64>,
    pub status: AttemptStatus,
    pub remark_reason_hash: Option<[u8; 32]>,
    pub bump: u8,
}

impl StudentAttempt {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 8 + 9 + 33 + 9 + 9 + 1 + 33 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct QuestionBatchItem {
    pub supabase_question_id_hash: [u8; 32],
    pub content_hash: [u8; 32],
    pub course_code_hash: [u8; 32],
}

impl QuestionBatchItem {
    pub const LEN: usize = 32 + 32 + 32;
}

#[account]
pub struct QuestionBatch {
    pub lecturer: Pubkey,
    pub batch_id: [u8; 32],
    pub questions: Vec<QuestionBatchItem>,
    pub created_at: i64,
    pub bump: u8,
}

impl QuestionBatch {
    pub const BASE_LEN: usize = 8 + 32 + 32 + 4 + 8 + 1;
    pub const MAX_QUESTIONS: usize = 15;

    pub const LEN: usize = Self::BASE_LEN + (Self::MAX_QUESTIONS * QuestionBatchItem::LEN);
}
