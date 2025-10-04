use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

use crate::state::{MarketState, OutcomeSide, Reserves};
use std::mem::size_of;

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct Market {
    pub creator: Pubkey,
    pub question_hash: [u8; 32],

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
            + size_of::<[u8; 32]>()
            + size_of::<u16>()
            + size_of::<u64>()
            + size_of::<u8>()
            + size_of::<MarketState>()
            + size_of::<OutcomeSide>()
            + size_of::<Reserves>()
    };
}
