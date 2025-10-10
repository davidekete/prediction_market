use solana_program::program::{invoke, invoke_signed};
use solana_program::program_error::ProgramError;
use solana_program::program_pack::Pack;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    pubkey::Pubkey,
    rent::Rent,
    sysvar::Sysvar,
};
use solana_system_interface;
use spl_associated_token_account as ata;
use spl_token::id as spl_token_id;
use spl_token::instruction as token_instruction;
use spl_token::state::{Account as SplAccount, Mint as SplMint};

pub fn create_and_init_mint_pda(
    accounts: &[AccountInfo],
    mint_authority: &Pubkey,
    mint_seeds: &[&[u8]],
) -> ProgramResult {
    let acc_iter = &mut accounts.iter();

    let payer = next_account_info(acc_iter)?;
    let token_mint = next_account_info(acc_iter)?;
    let system_program = next_account_info(acc_iter)?;

    let lamports = Rent::get()?.minimum_balance(SplMint::LEN);

    if !payer.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    invoke_signed(
        &solana_system_interface::instruction::create_account(
            &payer.key,
            &token_mint.key,
            lamports,
            SplMint::LEN as u64,
            &spl_token_id(),
        ),
        &[payer.clone(), token_mint.clone(), system_program.clone()],
        &[mint_seeds],
    )?;

    let initialize_ix = token_instruction::initialize_mint2(
        &spl_token_id(),
        token_mint.key,
        mint_authority,
        None,
        6u8,
    )?;

    invoke(&initialize_ix, &[token_mint.clone()])?;

    Ok(())
}

pub fn create_ata_for(accounts: &[AccountInfo]) -> ProgramResult {
    let acc_iter = &mut accounts.iter();

    let payer = next_account_info(acc_iter)?;
    let owner = next_account_info(acc_iter)?;
    let ata_acc = next_account_info(acc_iter)?;
    let token_mint = next_account_info(acc_iter)?;
    let token_program = next_account_info(acc_iter)?;
    let system_program = next_account_info(acc_iter)?;
    let ata_program = next_account_info(acc_iter)?;

    let expected_ata = ata::get_associated_token_address(owner.key, token_mint.key);

    if ata_acc.key != &expected_ata {
        return Err(ProgramError::InvalidArgument);
    }

    if !payer.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let ata_instruction = ata::instruction::create_associated_token_account_idempotent(
        payer.key,
        owner.key,
        token_mint.key,
        &spl_token_id(),
    );

    invoke(
        &ata_instruction,
        &[
            payer.clone(),
            ata_acc.clone(),
            owner.clone(),
            token_mint.clone(),
            system_program.clone(),
            token_program.clone(),
            ata_program.clone(),
        ],
    )?;

    Ok(())
}

pub fn burn_user_tokens(accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let acc_iter = &mut accounts.iter();
    let mint_account = next_account_info(acc_iter)?;
    let owner_account = next_account_info(acc_iter)?; //authority
    let ata_token_acc = next_account_info(acc_iter)?;
    // let token_program = next_account_info(acc_iter)?;

    if !owner_account.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let token_account = SplAccount::unpack(&ata_token_acc.try_borrow_data()?)?;

    if token_account.mint != *mint_account.key {
        return Err(ProgramError::InvalidAccountData); // wrong mint for this token account
    }

    if token_account.owner != *owner_account.key {
        return Err(ProgramError::InvalidAccountData);
    }

    let mint = SplMint::unpack(&mint_account.try_borrow_data()?)?;
    let decimals = mint.decimals;

    let amount_base = amount
        .checked_mul(10u64.pow(decimals as u32))
        .ok_or(ProgramError::InvalidArgument)?;

    let burn_instruction = token_instruction::burn_checked(
        &spl_token_id(),
        ata_token_acc.key,
        mint_account.key,
        owner_account.key,
        &[],
        amount_base,
        decimals,
    )?;

    invoke(
        &burn_instruction,
        &[
            ata_token_acc.clone(),
            mint_account.clone(),
            owner_account.clone(),
        ],
    )?;

    Ok(())
}
