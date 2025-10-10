use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

use crate::processors::consts::MAX_QUESTION_LEN;
use crate::state::{MarketState, OutcomeSide, Reserves};
use solana_program::program_error::ProgramError;
use std::mem::size_of;

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct Market {
    pub creator: Pubkey,
    pub question_len: u8,
    pub question: [u8; MAX_QUESTION_LEN],

    pub collateral_mint: Pubkey,
    pub yes_mint: Pubkey,
    pub no_mint: Pubkey,
    pub vault: Pubkey,
    pub fee_vault: Pubkey,

    pub fee_bps: u16,
    pub close_slot: u64,
    pub collateral_decimals: u8,

    pub state: MarketState,
    pub resolved_to: OutcomeSide,

    pub reserves: Reserves,
}

impl Market {
    pub const SIZE: usize = {
        size_of::<Pubkey>() * 6
            + size_of::<u8>()
            + MAX_QUESTION_LEN
            + size_of::<u16>()
            + size_of::<u64>()
            + size_of::<u8>()
            + size_of::<MarketState>()
            + size_of::<OutcomeSide>()
            + size_of::<Reserves>()
    };

    pub fn new(
        creator: Pubkey,
        question: &[u8],
        collateral_mint: Pubkey,
        yes_mint: Pubkey,
        no_mint: Pubkey,
        vault: Pubkey,
        fee_vault: Pubkey,
        fee_bps: u16,
        close_slot: u64,
        collateral_decimals: u8,
    ) -> Result<Self, ProgramError> {
        let question_len = question.len();

        if question_len > MAX_QUESTION_LEN {
            return Err(ProgramError::InvalidInstructionData);
        }

        let mut padded_question = [0u8; MAX_QUESTION_LEN];

        padded_question[..question_len].copy_from_slice(question);

        let reserves = Reserves { x_yes: 0, y_no: 0 };

        Ok(Self {
            creator,
            question_len: question_len as u8,
            question: padded_question,
            collateral_mint,
            yes_mint,
            no_mint,
            vault,
            fee_vault,
            fee_bps,
            close_slot,
            collateral_decimals,
            state: MarketState::Trading,
            resolved_to: OutcomeSide::Undecided,
            reserves,
        })
    }
}
