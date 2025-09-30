use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_question_id_hash: [u8; 32])]
pub struct CreateQuestionMetadata<'info> {
    #[account(
        init,
        payer = signer,
        space = QuestionMetadata::LEN,
        seeds = [b"question", lecturer_profile.key().as_ref(), supabase_question_id_hash.as_ref()],
        bump
    )]
    pub question_metadata: Account<'info, QuestionMetadata>,
    #[account(
        seeds = [b"lecturer", signer.key().as_ref(), lecturer_profile.supabase_id_hash.as_ref()],
        bump = lecturer_profile.bump,
        constraint = lecturer_profile.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer_profile: Account<'info, LecturerProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn create_question_metadata(
    ctx: Context<CreateQuestionMetadata>,
    supabase_question_id_hash: [u8; 32],
    content_hash: [u8; 32],
    course_code_hash: [u8; 32],
) -> Result<()> {
    let question_metadata = &mut ctx.accounts.question_metadata;
    question_metadata.lecturer = ctx.accounts.lecturer_profile.key();
    question_metadata.supabase_question_id_hash = supabase_question_id_hash;
    question_metadata.content_hash = content_hash;
    question_metadata.course_code_hash = course_code_hash;
    question_metadata.bump = ctx.bumps.question_metadata;
    Ok(())
}

use crate::state::examinator::QuestionBatchItem;

#[derive(Accounts)]
#[instruction(batch_id: [u8; 32])]
pub struct CreateQuestionBatch<'info> {
    #[account(
        init,
        payer = signer,
        space = QuestionBatch::LEN,
        seeds = [b"batch", lecturer_profile.key().as_ref(), batch_id.as_ref()],
        bump
    )]
    pub question_batch: Account<'info, QuestionBatch>,
    #[account(
        seeds = [b"lecturer", signer.key().as_ref(), lecturer_profile.supabase_id_hash.as_ref()],
        bump = lecturer_profile.bump,
        constraint = lecturer_profile.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer_profile: Account<'info, LecturerProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn create_question_batch(
    ctx: Context<CreateQuestionBatch>,
    batch_id: [u8; 32],
    questions: Vec<QuestionBatchItem>,
) -> Result<()> {
    require!(questions.len() <= 15, ErrorCode::BatchTooLarge);
    require!(!questions.is_empty(), ErrorCode::EmptyBatch);

    let question_batch = &mut ctx.accounts.question_batch;
    question_batch.lecturer = ctx.accounts.lecturer_profile.key();
    question_batch.batch_id = batch_id;
    question_batch.questions = questions;
    question_batch.created_at = Clock::get()?.unix_timestamp;
    question_batch.bump = ctx.bumps.question_batch;

    Ok(())
}

#[derive(Accounts)]
#[instruction(batch_id: [u8; 32])]
pub struct QueryQuestionBatch<'info> {
    #[account(
        seeds = [b"batch", lecturer.key().as_ref(), batch_id.as_ref()],
        bump = question_batch.bump,
        has_one = lecturer @ ErrorCode::Unauthorized
    )]
    pub question_batch: Account<'info, QuestionBatch>,
    pub lecturer: Account<'info, LecturerProfile>,
}

#[derive(Accounts)]
#[instruction(supabase_question_id_hash: [u8; 32])]
pub struct UpdateQuestionMetadata<'info> {
    #[account(
        mut,
        seeds = [b"question", lecturer.key().as_ref(), supabase_question_id_hash.as_ref()],
        bump = question_metadata.bump,
        has_one = lecturer
    )]
    pub question_metadata: Account<'info, QuestionMetadata>,
    #[account(
        seeds = [b"lecturer", signer.key().as_ref(), lecturer.supabase_id_hash.as_ref()],
        bump = lecturer.bump,
        constraint = lecturer.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer: Account<'info, LecturerProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn update_question_metadata(
    ctx: Context<UpdateQuestionMetadata>,
    _supabase_question_id_hash: [u8; 32],
    new_content_hash: [u8; 32],
    new_course_code_hash: [u8; 32],
) -> Result<()> {
    let question_metadata = &mut ctx.accounts.question_metadata;
    question_metadata.content_hash = new_content_hash;
    question_metadata.course_code_hash = new_course_code_hash;
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Batch size too large (max 15 questions)")]
    BatchTooLarge,
    #[msg("Cannot create empty batch")]
    EmptyBatch,
}
