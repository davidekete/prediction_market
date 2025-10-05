use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::program_error::ProgramError;

use crate::state::TradeSide;

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum PredictionMarketInstructions {
    CreateMarket {
        market_question: String,
        fee_bps: u16,
        duration_slots: u64,
    },

    SeedLiquidity {
        amount: u64,
    },

    Trade {
        trade_side: TradeSide,
        amount_in: u64,
        max_slippage: u16,
    },

    Resolve {
        outcome: bool,
    },

    Redeem {
        amount: u64,
    },
}

impl PredictionMarketInstructions {
    pub fn unpack(input: &[u8]) -> Result<Self, ProgramError> {
        Self::try_from_slice(input).map_err(|_| ProgramError::InvalidInstructionData)
    }

    pub fn pack(&self) -> Vec<u8> {
        borsh::to_vec(self).expect("Borsh serialization cannot fail")
    }
}
