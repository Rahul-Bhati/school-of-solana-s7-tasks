//-------------------------------------------------------------------------------
///
/// TASK: Implement the remove comment functionality for the Twitter program
/// 
/// Requirements:
/// - Close the comment account and return rent to comment author
/// 
/// NOTE: No implementation logic is needed in the function body - this 
/// functionality is achieved entirely through account constraints!
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::hash;

use crate::states::*;

pub fn remove_comment(_ctx: Context<RemoveCommentContext>) -> Result<()> {
        // All logic handled by account constraints!
    Ok(())
}

#[derive(Accounts)]
pub struct RemoveCommentContext<'info> {
    pub comment_author: Signer<'info>,
    #[account(
        mut,
        close = comment_author,
        seeds = [
            b"COMMENT_SEED",
            comment_author.key().as_ref(),
            // seed should match exactly how it was in add_comment
            &hash(comment.content.as_bytes()).to_bytes(),
            comment.parent_tweet.key().as_ref()
        ],
        bump = comment.bump,
        has_one = comment_author,
    )]
    pub comment: Account<'info, Comment>,
}
