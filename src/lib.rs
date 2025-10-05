pub mod errors;
pub mod instructions;
pub mod state;
pub mod processors;

use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, pubkey::Pubkey,
};

use crate::instructions::PredictionMarketInstructions;

entrypoint!(process_instructions);

pub fn process_instructions(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instructions = PredictionMarketInstructions::unpack(instruction_data)?;

    match instructions {
        PredictionMarketInstructions::CreateMarket {
            market_question,
            fee_bps,
            duration_slots,
        } => todo!(),
        PredictionMarketInstructions::SeedLiquidity { amount } => todo!(),
        PredictionMarketInstructions::Trade {
            trade_side,
            amount_in,
            max_slippage,
        } => todo!(),
        PredictionMarketInstructions::Resolve { outcome } => todo!(),
        PredictionMarketInstructions::Redeem { amount } => todo!(),
    }
}
