use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Clone, Copy, Debug)]
pub enum TradeSide {
    BuyYes,
    SellYes,
    BuyNo,
    SellNo,
}
