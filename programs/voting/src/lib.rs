use anchor_lang::prelude::*;

declare_id!("9mex44umxGUzew6t3UUx3rbxLEru2sqY7bhT57K11SBT");

#[program]
pub mod voting {
    use super::*;

    pub fn initialize_poll(
        ctx: Context<InitializePoll>,
        _poll_id: u64,
        poll_name: String,
        poll_description: String,
        start_time: u64,
        end_time: u64,
    ) -> Result<()> {
        let poll = &mut ctx.accounts.poll;
        poll.poll_name = poll_name;
        poll.poll_description = poll_description;
        poll.start_time = start_time;
        poll.end_time = end_time;
        Ok(())
    }

    pub fn initialize_candidate(
        ctx: Context<InitializeCandidate>,
        _poll_id: u64,
        candidate_name: String,
    ) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate;
        candidate.name = candidate_name;
        candidate.votes = 0;
        Ok(())
    }

    pub fn vote(
        ctx: Context<Vote>,
        _poll_id: u64,
        _candidate_name: String,
    ) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate;
        let poll = &ctx.accounts.poll;
        let current_time = Clock::get()?.unix_timestamp as u64;

        if current_time < poll.start_time {
            return Err(ErrorCode::PollNotStarted.into());
        }

        if current_time > poll.end_time {
            return Err(ErrorCode::PollEnded.into());
        }

        candidate.votes += 1;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct InitializePoll<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init_if_needed,
        payer = signer,
        space = 8 + Poll::INIT_SPACE,
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(poll_id: u64, candidate_name: String)]
pub struct InitializeCandidate<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init_if_needed,
        payer = signer,
        space = 8 + Candidate::INIT_SPACE,
        seeds = [poll_id.to_le_bytes().as_ref(), candidate_name.as_bytes()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,

    #[account(
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(poll_id: u64, candidate_name: String)]
pub struct Vote<'info> {
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    #[account(
        mut,
        seeds = [poll_id.to_le_bytes().as_ref(), candidate_name.as_bytes()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,
}

#[account]
#[derive(InitSpace)]
pub struct Poll {
    #[max_len(32)]
    pub poll_name: String,
    #[max_len(150)]
    pub poll_description: String,
    pub start_time: u64,
    pub end_time: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Candidate {
    #[max_len(32)]
    pub name: String,
    pub votes: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("The poll is not Started Yet")]
    PollNotStarted,
    #[msg("The poll has Ended")]
    PollEnded,
    #[msg("You have already voted in the poll")]
    AlreadyVoted,
}














































