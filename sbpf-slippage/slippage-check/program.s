// sBPF Assembly: Slippage check supporting SPL Token and Token2022

// Offsets within AccountInfo (relative to r1)
.equ ACCOUNT_DATA_PTR,     0x0050
.equ ACCOUNT_DATA_LEN,     0x0058

// Offset within token account data (relative to data_ptr)
.equ TOKEN_ACCOUNT_BALANCE, 0x00a0

.globl entrypoint
entrypoint:
    // r1: pointer to AccountInfo for the single token account

    // Load AccountInfo.data_ptr and AccountInfo.data_len
    ldxdw r5, [r1+ACCOUNT_DATA_PTR]  // r5 = data_ptr
    ldxdw r2, [r1+ACCOUNT_DATA_LEN]  // r2 = data_len

    // Compute instruction data pointer = data_ptr + data_len
    mov r6, r5
    add r6, r2                       // r6 = ix_data_ptr

    // Load required minimum amount (u64) from instruction data
    ldxdw r3, [r6+0]                 // r3 = required amount

    // Load token account balance from data_ptr + 0x00a0
    mov r7, r5
    add r7, TOKEN_ACCOUNT_BALANCE
    ldxdw r4, [r7+0]                 // r4 = available balance

    // Success if balance >= required amount
    jge r4, r3, end                  // if balance >= min -> success

    // Failure path: log and return error code 1
    lddw r1, e                       // r1 = &"Slippage exceeded"
    lddw r2, 17                      // r2 = len("Slippage exceeded")
    call sol_log_                    // log message
    lddw r0, 1                       // r0 = error code 1
    exit

end:
    mov r0, 0                        // success
    exit

.rodata
e:  .ascii "Slippage exceeded"


