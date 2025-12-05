use anchor_lang::prelude::*;

// Yaha pe tumhara program ID aayega (filhaal Anchor.toml se baad me replace karenge)
declare_id!("5BinquKhsAGKLYqKjzxEXdqH3XxCccifX7wUtLQzR6ff");

#[program]
pub mod upgrade_program {
    use super::*;

    pub fn propose_upgrade(
        ctx: Context<ProposeUpgrade>,
        new_program_buffer: Pubkey,
        description: String,
    ) -> Result<()> {
        // TODO:
        // - Create UpgradeProposal account
        // - Set timelock_until = now + 48h
        // - Store description, buffer, proposer
        // - Emit event
        Ok(())
    }

    pub fn approve_upgrade(
        ctx: Context<ApproveUpgrade>,
        proposal_id: u64,
    ) -> Result<()> {
        // TODO:
        // - Check caller is in multisig members
        // - Add approval if not already present
        // - If threshold met, update status / timelock
        Ok(())
    }

    pub fn execute_upgrade(
        ctx: Context<ExecuteUpgrade>,
        proposal_id: u64,
    ) -> Result<()> {
        // TODO:
        // - Check timelock passed
        // - Check approvals >= threshold
        // - (For now) Just mark proposal Executed
        // - Emit event
        Ok(())
    }

    pub fn cancel_upgrade(
        ctx: Context<CancelUpgrade>,
        proposal_id: u64,
    ) -> Result<()> {
        // TODO:
        // - Only multisig authority
        // - Only if not executed
        // - Mark Cancelled
        Ok(())
    }

    pub fn migrate_account(
        ctx: Context<MigrateAccount>,
        old_account: Pubkey,
    ) -> Result<()> {
        // TODO: For assignment, you can keep this as stub, or simple mock
        Ok(())
    }
}

// ------------- Accounts & Enums -------------

#[account]
pub struct UpgradeProposal {
    pub id: u64,
    pub proposer: Pubkey,
    pub program: Pubkey,
    pub new_buffer: Pubkey,
    pub description: String,
    pub proposed_at: i64,
    pub timelock_until: i64,
    pub approvals: Vec<Pubkey>,
    pub approval_threshold: u8,
    pub status: UpgradeStatus,
    pub executed_at: Option<i64>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum UpgradeStatus {
    Proposed,
    Approved,
    TimelockActive,
    Executed,
    Cancelled,
}

#[account]
pub struct MultisigConfig {
    pub members: Vec<Pubkey>,
    pub threshold: u8,
    pub upgrade_authority: Pubkey,
}

#[account]
pub struct ProgramUpgradeState {
    pub authority: Pubkey,
    pub upgrade_buffer: Pubkey,
    pub timelock_duration: i64,
    pub pending_upgrade: Option<PendingUpgrade>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PendingUpgrade {
    pub new_program_hash: [u8; 32],
    pub scheduled_time: i64,
    pub proposal_time: i64,
    pub approved_by: Vec<Pubkey>,
}

#[account]
pub struct AccountVersion {
    pub version: u32,
    pub migrated: bool,
    pub migrated_at: Option<i64>,
}

// ------------- Context Structs -------------

#[derive(Accounts)]
pub struct ProposeUpgrade<'info> {
    #[account(mut)]
    pub proposer: Signer<'info>,
    // proposal PDA, program account, system_program, rent, etc. yahan baad me add karenge
}

#[derive(Accounts)]
pub struct ApproveUpgrade<'info> {
    pub approver: Signer<'info>,
    // proposal account, multisig config, etc.
}

#[derive(Accounts)]
pub struct ExecuteUpgrade<'info> {
    pub authority: Signer<'info>,
    // proposal, program upgrade state, etc.
}

#[derive(Accounts)]
pub struct CancelUpgrade<'info> {
    pub authority: Signer<'info>,
    // proposal
}

#[derive(Accounts)]
pub struct MigrateAccount<'info> {
    // old and new account references
}
