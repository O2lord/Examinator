use anchor_lang::prelude::*;
pub mod state;
pub use state::*;

pub mod instructions;
pub use instructions::*;

pub mod error;
pub use error::*;

declare_id!("AiLZhuUBYgr2ZkRZHDBscg15ifok5vEa1aeUyA6aJmoe");

#[program]
pub mod examinator {
    use super::*;

    // Lecturer Profile Instructions
    pub fn create_lecturer_profile(
        ctx: Context<CreateLecturerProfile>,
        supabase_id_hash: [u8; 32],
    ) -> Result<()> {
        instructions::create_lecturer_profile(ctx, supabase_id_hash)
    }

    pub fn update_lecturer_profile(
        ctx: Context<UpdateLecturerProfile>,
        supabase_id_hash: [u8; 32],
        new_supabase_id_hash: [u8; 32],
    ) -> Result<()> {
        instructions::update_lecturer_profile(ctx, supabase_id_hash, new_supabase_id_hash)
    }

    // Student Profile Instructions
    pub fn create_student_profile(
        ctx: Context<CreateStudentProfile>,
        supabase_id_hash: [u8; 32],
    ) -> Result<()> {
        instructions::create_student_profile(ctx, supabase_id_hash)
    }

    pub fn update_student_profile(
        ctx: Context<UpdateStudentProfile>,
        supabase_id_hash: [u8; 32],
        new_supabase_id_hash: [u8; 32],
    ) -> Result<()> {
        instructions::update_student_profile(ctx, supabase_id_hash, new_supabase_id_hash)
    }

    // Question Management Instructions
    pub fn create_question_metadata(
        ctx: Context<CreateQuestionMetadata>,
        supabase_question_id_hash: [u8; 32],
        content_hash: [u8; 32],
        course_code_hash: [u8; 32],
    ) -> Result<()> {
        instructions::create_question_metadata(
            ctx,
            supabase_question_id_hash,
            content_hash,
            course_code_hash,
        )
    }

    pub fn update_question_metadata(
        ctx: Context<UpdateQuestionMetadata>,
        supabase_question_id_hash: [u8; 32],
        new_content_hash: [u8; 32],
        new_course_code_hash: [u8; 32],
    ) -> Result<()> {
        instructions::update_question_metadata(
            ctx,
            supabase_question_id_hash,
            new_content_hash,
            new_course_code_hash,
        )
    }

    pub fn create_question_batch(
        ctx: Context<CreateQuestionBatch>,
        batch_id: [u8; 32],
        questions: Vec<QuestionBatchItem>,
    ) -> Result<()> {
        instructions::create_question_batch(ctx, batch_id, questions)
    }

    // Exam Management Instructions
    pub fn create_exam_metadata(
        ctx: Context<CreateExamMetadata>,
        supabase_exam_id_hash: [u8; 32],
        config_hash: [u8; 32],
        start_ts: i64,
        end_ts: i64,
        published: bool,
    ) -> Result<()> {
        instructions::create_exam_metadata(
            ctx,
            supabase_exam_id_hash,
            config_hash,
            start_ts,
            end_ts,
            published,
        )
    }

    pub fn update_exam_metadata(
        ctx: Context<UpdateExamMetadata>,
        supabase_exam_id_hash: [u8; 32],
        new_config_hash: [u8; 32],
        new_start_ts: i64,
        new_end_ts: i64,
        new_published: bool,
    ) -> Result<()> {
        instructions::update_exam_metadata(
            ctx,
            supabase_exam_id_hash,
            new_config_hash,
            new_start_ts,
            new_end_ts,
            new_published,
        )
    }

    pub fn publish_exam(ctx: Context<PublishExam>, supabase_exam_id_hash: [u8; 32]) -> Result<()> {
        publish_exam::publish_exam(ctx, supabase_exam_id_hash)
    }

    pub fn unpublish_exam(
        ctx: Context<UnpublishExam>,
        supabase_exam_id_hash: [u8; 32],
    ) -> Result<()> {
        publish_exam::unpublish_exam(ctx, supabase_exam_id_hash)
    }

    // Student Exam Attempt Instructions
    pub fn start_student_attempt(
        ctx: Context<StartStudentAttempt>,
        supabase_attempt_id_hash: [u8; 32],
    ) -> Result<()> {
        instructions::start_student_attempt(ctx, supabase_attempt_id_hash)
    }

    pub fn submit_student_answers(
        ctx: Context<SubmitStudentAnswers>,
        supabase_attempt_id_hash: [u8; 32],
        answers_hash: [u8; 32],
    ) -> Result<()> {
        instructions::submit_student_answers(ctx, supabase_attempt_id_hash, answers_hash)
    }

    pub fn request_remark(
        ctx: Context<RequestRemark>,
        supabase_attempt_id_hash: [u8; 32],
        reason_hash: [u8; 32],
    ) -> Result<()> {
        instructions::request_remark(ctx, supabase_attempt_id_hash, reason_hash)
    }

    pub fn finalize_student_score(
        ctx: Context<FinalizeStudentScore>,
        supabase_attempt_id_hash: [u8; 32],
        final_score: u64,
        max_possible_score: u64,
    ) -> Result<()> {
        instructions::finalize_student_score(
            ctx,
            supabase_attempt_id_hash,
            final_score,
            max_possible_score,
        )
    }
}
