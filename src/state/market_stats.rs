use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct MarketStats {
   pub next_market_id: u64
}

impl MarketStats {
   pub const SIZE: usize = {
      std::mem::size_of::<u64>()
   };

   pub fn new() -> Self{
      Self {
         next_market_id: 0
      }
   }
}
