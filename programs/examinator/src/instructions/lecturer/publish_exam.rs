use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_exam_id_hash: [u8; 32])]
pub struct PublishExam<'info> {
    #[account(
        mut,
        seeds = [b"exam", lecturer.key().as_ref(), supabase_exam_id_hash.as_ref()],
        bump = exam_metadata.bump,
        has_one = lecturer
    )]
    pub exam_metadata: Account<'info, ExamMetadata>,
    #[account(
        seeds = [b"lecturer", signer.key().as_ref(), lecturer.supabase_id_hash.as_ref()],
        bump = lecturer.bump,
        constraint = lecturer.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer: Account<'info, LecturerProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn publish_exam(ctx: Context<PublishExam>, _supabase_exam_id_hash: [u8; 32]) -> Result<()> {
    let exam_metadata = &mut ctx.accounts.exam_metadata;
    let clock = Clock::get()?;
    let current_time = clock.unix_timestamp;

    require!(
        exam_metadata.start_ts > current_time,
        ErrorCode::ExamAlreadyStarted
    );

    exam_metadata.published = true;

    emit!(ExamPublishedEvent {
        exam: exam_metadata.key(),
        lecturer: ctx.accounts.lecturer.key(),
        supabase_exam_id_hash: exam_metadata.supabase_exam_id_hash,
        published_at: current_time,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(supabase_exam_id_hash: [u8; 32])]
pub struct UnpublishExam<'info> {
    #[account(
        mut,
        seeds = [b"exam", lecturer.key().as_ref(), supabase_exam_id_hash.as_ref()],
        bump = exam_metadata.bump,
        has_one = lecturer
    )]
    pub exam_metadata: Account<'info, ExamMetadata>,
    #[account(
        seeds = [b"lecturer", signer.key().as_ref(), lecturer.supabase_id_hash.as_ref()],
        bump = lecturer.bump,
        constraint = lecturer.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer: Account<'info, LecturerProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn unpublish_exam(ctx: Context<UnpublishExam>, _supabase_exam_id_hash: [u8; 32]) -> Result<()> {
    let exam_metadata = &mut ctx.accounts.exam_metadata;
    let clock = Clock::get()?;
    let current_time = clock.unix_timestamp;

    require!(
        exam_metadata.start_ts > current_time,
        ErrorCode::ExamAlreadyStarted
    );

    exam_metadata.published = false;

    emit!(ExamUnpublishedEvent {
        exam: exam_metadata.key(),
        lecturer: ctx.accounts.lecturer.key(),
        supabase_exam_id_hash: exam_metadata.supabase_exam_id_hash,
        unpublished_at: current_time,
    });

    Ok(())
}

#[event]
pub struct ExamPublishedEvent {
    pub exam: Pubkey,
    pub lecturer: Pubkey,
    pub supabase_exam_id_hash: [u8; 32],
    pub published_at: i64,
}

#[event]
pub struct ExamUnpublishedEvent {
    pub exam: Pubkey,
    pub lecturer: Pubkey,
    pub supabase_exam_id_hash: [u8; 32],
    pub unpublished_at: i64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Cannot publish/unpublish exam that has already started")]
    ExamAlreadyStarted,
}
