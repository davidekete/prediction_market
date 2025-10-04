use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshDeserialize, BorshSerialize, Clone, Copy, Default)]
pub struct Bumps {
    pub market_bump: u8,
    pub yes_mint_bump: u8,
    pub no_mint_bump: u8,
    pub vault_bump: u8,
    pub fee_vault_bump: u8,
}

/// Synthetic reserves for YES/NO constant-product pricing.
/// Probability-like display: p_yes = y_no / (x_yes + y_no).
#[derive(BorshSerialize, BorshDeserialize, Clone, Copy, Default)]
pub struct Reserves {
    pub x_yes: u128,
    pub y_no: u128,
}
