//-------------------------------------------------------------------------------
///
/// TASK: Implement the remove reaction functionality for the Twitter program
/// 
/// Requirements:
/// - Verify that the tweet reaction exists and belongs to the reaction author
/// - Decrement the appropriate counter (likes or dislikes) on the tweet
/// - Close the tweet reaction account and return rent to reaction author
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;

use crate::errors::TwitterError;
use crate::states::*;

pub fn remove_reaction(ctx: Context<RemoveReactionContext>) -> Result<()> {
    let tweet = &mut ctx.accounts.tweet;
    let tweet_reaction = &mut ctx.accounts.tweet_reaction;

    // Authorization: the author must match
    // require_keys_eq!(tweet_reaction.reaction_author, ctx.accounts.reaction_author.key(), TwitterError::Unauthorized);

    // Decrement the corresponding counter
    match tweet_reaction.reaction {
        ReactionType::Like => {
            if tweet.likes > 0 { tweet.likes -= 1; }
        },
        ReactionType::Dislike => {
            if tweet.dislikes > 0 { tweet.dislikes -= 1; }
        },
    }

    // Account is closed and rent is refunded automatically by anchor when marked as close
    Ok(())
}

#[derive(Accounts)]
pub struct RemoveReactionContext<'info> {
    pub reaction_author: Signer<'info>,
    #[account(
        mut,
        close = reaction_author,
        seeds = [
            b"TWEET_REACTION_SEED",
            reaction_author.key().as_ref(),
            tweet.key().as_ref()
        ],
        bump = tweet_reaction.bump,
        has_one = reaction_author,
    )]
    pub tweet_reaction: Account<'info, Reaction>,

    #[account(mut)]
    pub tweet: Account<'info, Tweet>,
}
