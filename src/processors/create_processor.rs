use crate::processors::consts::{MARKET_SEED_STR, MARKET_STATS_SEED, NO_SEED, YES_SEED};
use crate::processors::utils::tokens::{create_and_init_mint_pda, create_ata_for};
use crate::state::market::Market;
use crate::state::market_stats::MarketStats;
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::account_info::{next_account_info, AccountInfo};
use solana_program::entrypoint::ProgramResult;
use solana_program::program::invoke_signed;
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;
use solana_program::{msg, rent::Rent, sysvar::clock::Clock, sysvar::Sysvar};
use solana_system_interface;
use spl_associated_token_account::solana_program::program_pack::Pack;
use spl_token::state::Mint as SplMint;

fn load_or_init_market_stats(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
) -> Result<MarketStats, ProgramError> {
    let acc_iter = &mut accounts.iter();
    let market_creator_info = next_account_info(acc_iter)?;
    let market_stats_info = next_account_info(acc_iter)?; // Creator's stat account
    let system_program = next_account_info(acc_iter)?;

    let market_stats_seeds = &[MARKET_STATS_SEED, market_creator_info.key.as_ref()];

    let (market_stats_pda, stats_bump) =
        Pubkey::find_program_address(market_stats_seeds, program_id);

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
            &[&[
                MARKET_STATS_SEED,
                market_creator_info.key.as_ref(),
                &[stats_bump],
            ]],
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
    let associated_token_program = next_account_info(acc_iter)?;
    let system_program = next_account_info(acc_iter)?;

    if !market_creator.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let mut market_stats = load_or_init_market_stats(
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
            &[market_bump],
        ]],
    )?;

    let yes_seeds = &[YES_SEED, market_pda_info.key.as_ref()];
    let no_seeds = &[NO_SEED, market_pda_info.key.as_ref()];

    let (yes_mint_pda, yes_mint_bump) = Pubkey::find_program_address(yes_seeds, program_id);

    if yes_mint_pda != *yes_mint_pda_info.key {
        return Err(ProgramError::InvalidInstructionData);
    }

    let (no_mint_pda, no_mint_bump) = Pubkey::find_program_address(no_seeds, program_id);

    if no_mint_pda != *no_mint_pda_info.key {
        return Err(ProgramError::InvalidInstructionData);
    }

    //Create YES and NO Token Mints
    create_and_init_mint_pda(
        &[
            market_creator.clone(),
            yes_mint_pda_info.clone(),
            system_program.clone(),
        ],
        &market_pda_info.key,
        &[YES_SEED, market_pda_info.key.as_ref(), &[yes_mint_bump]],
    )?;

    create_and_init_mint_pda(
        &[
            market_creator.clone(),
            no_mint_pda_info.clone(),
            system_program.clone(),
        ],
        &market_pda_info.key,
        &[NO_SEED, market_pda_info.key.as_ref(), &[no_mint_bump]],
    )?;

    // Create collateral vault and fee vault

    // Collateral Vault
    create_ata_for(&[
        market_creator.clone(),
        market_pda_info.clone(),
        vault_pda_info.clone(),
        collateral_mint.clone(),
        token_program.clone(),
        system_program.clone(),
        associated_token_program.clone(),
    ])?;

    //Fee Vault
    create_ata_for(&[
        market_creator.clone(),
        market_pda_info.clone(),
        fee_vault_pda_info.clone(),
        collateral_mint.clone(),
        token_program.clone(),
        system_program.clone(),
        associated_token_program.clone(),
    ])?;

    let mint_decimals = SplMint::unpack(&collateral_mint.try_borrow_data()?)?.decimals;

    if market_pda_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }

    let new_market = Market::new(
        *market_creator.key,
        market_question.as_bytes(),
        *collateral_mint.key,
        *yes_mint_pda_info.key,
        *no_mint_pda_info.key,
        *vault_pda_info.key,
        *fee_vault_pda_info.key,
        fee_bps,
        end_slot,
        mint_decimals,
    )?;

    new_market.serialize(&mut &mut market_pda_info.data.borrow_mut()[..])?;

    // Bump market id and write back to stats
    market_stats.next_market_id = market_stats.next_market_id.saturating_add(1);
    {
        let mut data = market_creator_stats.try_borrow_mut_data()?;
        market_stats
            .serialize(&mut &mut data[..])
            .map_err(|_| ProgramError::InvalidAccountData)?;
    }

    msg!(
        "CreateMarket OK (market {}, yes {}, no {})",
        market_pda,
        yes_mint_pda,
        no_mint_pda
    );

    Ok(())
}
