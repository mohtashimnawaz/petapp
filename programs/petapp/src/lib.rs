use anchor_lang::prelude::*;

declare_id!("6umByXrmrewoP1ELvgVwyFoaYGKAP7buQuBw6kpDygV9");

#[program]
pub mod petapp {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn mint_pet(ctx: Context<MintPet>, personality: String) -> Result<()> {
        let pet_account = &mut ctx.accounts.pet;
        pet_account.owner = *ctx.accounts.owner.key;
        pet_account.growth_stage = "egg".to_string();
        pet_account.accessories = vec![];
        pet_account.personality = personality;
        Ok(())
    }

    pub fn update_pet_state(
        ctx: Context<UpdatePetState>,
        growth_stage: String,
        accessories: Vec<String>,
        personality: String,
    ) -> Result<()> {
        let pet_account = &mut ctx.accounts.pet;
        pet_account.growth_stage = growth_stage;
        pet_account.accessories = accessories;
        pet_account.personality = personality;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

#[account]
pub struct Pet {
    pub owner: Pubkey,
    pub growth_stage: String,
    pub accessories: Vec<String>,
    pub personality: String,
}

#[derive(Accounts)]
pub struct MintPet<'info> {
    #[account(init, payer = owner, space = 8 + 32 + 4 + 20 + 4 + 100 + 4 + 20)]
    pub pet: Account<'info, Pet>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePetState<'info> {
    #[account(mut, has_one = owner)]
    pub pet: Account<'info, Pet>,
    pub owner: Signer<'info>,
}
