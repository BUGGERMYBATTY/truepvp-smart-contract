// File: programs/truepvp_backend/src/lib.rs
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};

declare_id!("3FW4SxQYGK7p2Cp5U422LmZdi3WbatBr9zWj4RGtmoXi");

#[program]
pub mod truepvp_backend {
    use super::*;
    pub fn create_game(ctx: Context<CreateGame>, wager_amount: u64) -> Result<()> {
        let game = &mut ctx.accounts.game;
        game.player_one = *ctx.accounts.player.key;
        game.wager_amount = wager_amount;
        game.is_active = true;
        game.player_two = Pubkey::default();
        let fee = (wager_amount as f64 * 0.015).round() as u64;
        if fee > 0 {
            let transfer_fee_instruction = system_instruction::transfer(
                ctx.accounts.player.to_account_info().key,
                ctx.accounts.treasury.to_account_info().key,
                fee,
            );
            invoke(
                &transfer_fee_instruction,
                &[
                    ctx.accounts.player.to_account_info(),
                    ctx.accounts.treasury.to_account_info(),
                    ctx.accounts.system_program.to_account_info(),
                ],
            )?;
        }
        if wager_amount > 0 {
            let transfer_wager_instruction = system_instruction::transfer(
                ctx.accounts.player.to_account_info().key,
                ctx.accounts.game.to_account_info().key,
                wager_amount,
            );
            invoke(
                &transfer_wager_instruction,
                 &[
                    ctx.accounts.player.to_account_info(),
                    ctx.accounts.game.to_account_info(),
                    ctx.accounts.system_program.to_account_info(),
                ],
            )?;
        }
        Ok(())
    }
    pub fn join_game(ctx: Context<JoinGame>) -> Result<()> {
        let game = &mut ctx.accounts.game;
        require!(game.player_one != *ctx.accounts.player.key, GameError::PlayerCannotJoinOwnGame);
        game.player_two = *ctx.accounts.player.key;
        Ok(())
    }
}
#[derive(Accounts)]
pub struct CreateGame<'info> {
    #[account(init, payer = player, space = 8 + 32 + 32 + 8 + 1)]
    pub game: Account<'info, GameState>,
    #[account(mut)]
    pub player: Signer<'info>,
    /// CHECK: This is the treasury account.
    #[account(mut)]
    pub treasury: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct JoinGame<'info> {
    #[account(mut)]
    pub game: Account<'info, GameState>,
    #[account(mut)]
    pub player: Signer<'info>,
}
#[account]
pub struct GameState {
    pub player_one: Pubkey,
    pub player_two: Pubkey,
    pub wager_amount: u64,
    pub is_active: bool,
}
#[error_code]
pub enum GameError {
    #[msg("A player cannot join their own game.")]
    PlayerCannotJoinOwnGame,
}
