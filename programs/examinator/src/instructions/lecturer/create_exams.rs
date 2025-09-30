use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(supabase_exam_id_hash: [u8; 32])]
pub struct CreateExamMetadata<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init,
        payer = signer,
        space = ExamMetadata::LEN,
        seeds = [b"exam", lecturer_profile.key().as_ref(), supabase_exam_id_hash.as_ref()],
        bump
    )]
    pub exam_metadata: Account<'info, ExamMetadata>,
    #[account(
        seeds = [b"lecturer", signer.key().as_ref(), lecturer_profile.supabase_id_hash.as_ref()],
        bump = lecturer_profile.bump,
        constraint = lecturer_profile.authority == signer.key() @ ErrorCode::Unauthorized
    )]
    pub lecturer_profile: Account<'info, LecturerProfile>,
    pub system_program: Program<'info, System>,
}

pub fn create_exam_metadata(
    ctx: Context<CreateExamMetadata>,
    supabase_exam_id_hash: [u8; 32],
    config_hash: [u8; 32],
    start_ts: i64,
    end_ts: i64,
    published: bool,
) -> Result<()> {
    let exam_metadata = &mut ctx.accounts.exam_metadata;
    exam_metadata.lecturer = ctx.accounts.lecturer_profile.key();
    exam_metadata.supabase_exam_id_hash = supabase_exam_id_hash;
    exam_metadata.config_hash = config_hash;
    exam_metadata.start_ts = start_ts;
    exam_metadata.end_ts = end_ts;
    exam_metadata.published = published;
    exam_metadata.bump = ctx.bumps.exam_metadata;
    Ok(())
}

#[derive(Accounts)]
#[instruction(supabase_exam_id_hash: [u8; 32])]
pub struct UpdateExamMetadata<'info> {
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

pub fn update_exam_metadata(
    ctx: Context<UpdateExamMetadata>,
    _supabase_exam_id_hash: [u8; 32],
    new_config_hash: [u8; 32],
    new_start_ts: i64,
    new_end_ts: i64,
    new_published: bool,
) -> Result<()> {
    let exam_metadata = &mut ctx.accounts.exam_metadata;
    exam_metadata.config_hash = new_config_hash;
    exam_metadata.start_ts = new_start_ts;
    exam_metadata.end_ts = new_end_ts;
    exam_metadata.published = new_published;
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
}
