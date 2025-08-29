use pinocchio::{
    account_info::AccountInfo,
    program_error::ProgramError,
    ProgramResult,
};
use pinocchio_token::instructions::Transfer;
use crate::instructions::helpers::LoanData;

pub struct RepayAccounts<'a> {
    pub borrower: &'a AccountInfo,
    pub protocol: &'a AccountInfo,
    pub loan: &'a AccountInfo,
    pub token_accounts: &'a [AccountInfo],
}

impl<'a> TryFrom<&'a [AccountInfo]> for RepayAccounts<'a> {
    type Error = ProgramError;

    fn try_from(accounts: &'a [AccountInfo]) -> Result<Self, Self::Error> {
        if accounts.len() < 4 {
            return Err(ProgramError::NotEnoughAccountKeys);
        }

        let borrower = &accounts[0];
        let protocol = &accounts[1];
        let loan = &accounts[2];
        let token_accounts = &accounts[4..]; // Skip token_program at index 3

        
        Ok(Self {
            borrower,
            protocol,
            loan,
            token_accounts,
        })
    }
}

pub struct Repay<'a> {
    pub accounts: RepayAccounts<'a>,
}

impl<'a> TryFrom<&'a [AccountInfo]> for Repay<'a> {
    type Error = ProgramError;

    fn try_from(accounts: &'a [AccountInfo]) -> Result<Self, Self::Error> {
        let accounts = RepayAccounts::try_from(accounts)?;
        Ok(Self { accounts })
    }
}

impl<'a> Repay<'a> {
    pub const DISCRIMINATOR: &'a u8 = &1;

    pub fn process(&self) -> ProgramResult {
        let loan_data = self.accounts.loan.try_borrow_data()?;

        if loan_data.len() == 0 || self.accounts.token_accounts.len() == 0 {
            return Ok(());
        }

        let entry_size = core::mem::size_of::<LoanData>();
        
        let num_entries = loan_data.len() / entry_size;
        let num_token_pairs = self.accounts.token_accounts.len() / 2;
        
        let entries_to_process = core::cmp::min(num_entries, num_token_pairs);

        for i in 0..entries_to_process {
            let start = i * entry_size;
            
            if start + 40 > loan_data.len() {
                break;
            }
            
            let amount_bytes = &loan_data[start + 32..start + 40];
            let amount = u64::from_le_bytes(amount_bytes.try_into().unwrap());

            if i * 2 + 1 >= self.accounts.token_accounts.len() {
                break;
            }

            let protocol_token_account = &self.accounts.token_accounts[i * 2];
            let borrower_token_account = &self.accounts.token_accounts[i * 2 + 1];

            Transfer {
                from: borrower_token_account,
                to: protocol_token_account,
                authority: self.accounts.borrower,
                amount,
            }.invoke()?;
        }

        Ok(())
    }
}
