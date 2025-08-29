use solana_program::{
    entrypoint, program_error::ProgramError, pubkey::Pubkey, 
    account_info::AccountInfo, msg
};

entrypoint!(process_instruction);

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> Result<(), ProgramError> {
    
    if accounts.len() != 1 {
        msg!("Expected exactly one account");
        return Err(ProgramError::InvalidArgument);
    }

    if instruction_data.len() != 8 {
        msg!("Expected exactly 8 bytes of instruction data");
        return Err(ProgramError::InvalidArgument);
    }

    let token_account = &accounts[0];
    
    
    let required_amount = u64::from_le_bytes([
        instruction_data[0], instruction_data[1], instruction_data[2], instruction_data[3],
        instruction_data[4], instruction_data[5], instruction_data[6], instruction_data[7]
    ]);

                
    msg!(&format!("Token account data length: {}", token_account.data_len()));

    let data = token_account.data.borrow();
    let first_bytes: Vec<String> = data.iter().take(32).map(|b| format!("{:02x}", b)).collect();
    msg!(&format!("First 32 bytes: {}", first_bytes.join(" ")));

    let possible_offsets = [64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 157, 160];
    
    for &offset in &possible_offsets {
        if offset + 8 <= data.len() {
            let balance_bytes = &data[offset..offset + 8];
            let balance = u64::from_le_bytes([
                balance_bytes[0], balance_bytes[1], balance_bytes[2], balance_bytes[3],
                balance_bytes[4], balance_bytes[5], balance_bytes[6], balance_bytes[7]
            ]);
            msg!(&format!("Balance at offset {}: {}", offset, balance));
        }
    }

    let balance_offset = 64;
    
    msg!(&format!("Using balance offset: {}", balance_offset));

    if token_account.data_len() < balance_offset + 8 {
        msg!("Token account data too short");
        return Err(ProgramError::InvalidAccountData);
    }

    let balance_bytes = &data[balance_offset..balance_offset + 8];
    let available_balance = u64::from_le_bytes([
        balance_bytes[0], balance_bytes[1], balance_bytes[2], balance_bytes[3],
        balance_bytes[4], balance_bytes[5], balance_bytes[6], balance_bytes[7]
    ]);

    
    msg!(&format!("Required amount: {}, Available balance: {}", required_amount, available_balance));

   
    if available_balance >= required_amount {
    
        Ok(())
    } else {
        
        msg!("Slippage exceeded");
        Err(ProgramError::InvalidArgument)
    }
}
