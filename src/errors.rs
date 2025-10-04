use solana_program::program_error::ProgramError;

#[repr(u32)]
pub enum MarketsError {
    InvalidFeeBps = 0x1000_0001,
    CloseInPast,
    MarketNotTrading,
    MarketNotRedeemable,
    CreatorCannotTrade,
    WrongWinnerToken,
    SlippageExceeded,
    AmountZero,
    MathOverflow,
}

impl From<MarketsError> for ProgramError {
    fn from(e: MarketsError) -> Self {
        ProgramError::Custom(e as u32)
    }
}
