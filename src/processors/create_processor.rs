use crate::processors::consts::{MARKET_SEED_STR, MARKET_STATS_SEED};
use crate::processors::utils::helpers::{canonicalize_question, question_hash32};
use crate::state::market::Market;
use crate::state::market_stats::MarketStats;
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::account_info::{AccountInfo, next_account_info};
use solana_program::entrypoint::ProgramResult;
use solana_program::program::invoke_signed;
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;
use solana_program::{msg, rent::Rent, sysvar::Sysvar, sysvar::clock::Clock};
use solana_system_interface;
use spl_token::instruction as token_instruction;

fn load_or_init_market_stats(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
) -> Result<MarketStats, ProgramError> {
    let acc_iter = &mut accounts.iter();
    let market_creator_info = next_account_info(acc_iter)?;
    let market_stats_info = next_account_info(acc_iter)?; // Creator's stat account
    let system_program = next_account_info(acc_iter)?;

    let market_stats_seeds = &[MARKET_STATS_SEED, market_creator_info.key.as_ref()];

    let (market_stats_pda, _bump) = Pubkey::find_program_address(market_stats_seeds, program_id);

    if market_stats_info.key != &market_stats_pda {
        return Err(ProgramError::InvalidArgument);
    }

    if market_stats_info.data_is_empty() {
        let lamports = Rent::get()?.minimum_balance(MarketStats::SIZE);

        invoke_signed(
            &solana_system_interface::instruction::create_account(
                &market_creator_info.key,
                market_stats_info.key,
                lamports,
                MarketStats::SIZE as u64,
                program_id,
            ),
            &[
                market_creator_info.clone(),
                market_stats_info.clone(),
                system_program.clone(),
            ],
            &[&[MARKET_STATS_SEED, market_creator_info.key.as_ref()]],
        )?;

        let new_stats = MarketStats::new();

        let mut data = &mut market_stats_info.data.borrow_mut()[..];
        new_stats.serialize(&mut data)?;

        return Ok(new_stats);
    }

    if market_stats_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }

    let stats: MarketStats = {
        let data = market_stats_info.try_borrow_data()?;
        MarketStats::try_from_slice(&data).map_err(|_| ProgramError::InvalidAccountData)?
    };

    Ok(stats)
}

pub fn process_create_market(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    market_question: String,
    fee_bps: u16,
    duration_slots: u64,
) -> ProgramResult {
    //if creator charges >= 100% of money in as fees
    if fee_bps >= (100 * 100) {
        return Err(ProgramError::InvalidInstructionData);
    }

    let clock = Clock::get()?;

    let end_slot = clock.slot.saturating_add(duration_slots);

    let acc_iter = &mut accounts.iter();

    //Accounts
    let market_creator = next_account_info(acc_iter)?;
    let market_creator_stats = next_account_info(acc_iter)?;
    let market_pda_info = next_account_info(acc_iter)?;
    let yes_mint_pda_info = next_account_info(acc_iter)?;
    let no_mint_pda_info = next_account_info(acc_iter)?;
    let collateral_mint = next_account_info(acc_iter)?;
    let vault_pda_info = next_account_info(acc_iter)?;
    let fee_vault_pda_info = next_account_info(acc_iter)?;
    let token_program = next_account_info(acc_iter)?;
    let system_program = next_account_info(acc_iter)?;

    let market_stats = load_or_init_market_stats(
        &program_id,
        &[
            market_creator.clone(),
            market_creator_stats.clone(),
            system_program.clone(),
        ],
    )?;

    let market_pda_seeds = &[
        MARKET_SEED_STR,
        market_creator.key.as_ref(),
        &market_stats.next_market_id.to_le_bytes(),
    ];

    let (market_pda, market_bump) = Pubkey::find_program_address(market_pda_seeds, program_id);

    if *market_pda_info.key != market_pda {
        return Err(ProgramError::InvalidInstructionData);
    }

    let market_lamports = Rent::get()?.minimum_balance(Market::SIZE);

    invoke_signed(
        &solana_system_interface::instruction::create_account(
            &market_creator.key,
            market_pda_info.key,
            market_lamports,
            Market::SIZE as u64,
            &program_id,
        ),
        &[
            market_creator.clone(),
            market_pda_info.clone(),
            system_program.clone(),
        ],
        &[&[
            MARKET_SEED_STR,
            market_creator.key.as_ref(),
            &market_stats.next_market_id.to_le_bytes(),
        ]],
    )?;

    Ok(())
}
