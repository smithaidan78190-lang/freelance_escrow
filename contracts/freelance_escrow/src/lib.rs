#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token, Address, Env,
    String,
};

#[contract]
pub struct FreelanceEscrowContract;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MilestoneStatus {
    Pending,
    Released,
    Cancelled,
    Disputed,
    Resolved,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Milestone {
    pub id: u32,
    pub client: Address,
    pub freelancer: Address,
    pub title: String,
    pub amount: i128,
    pub created_at: u32,
    pub due_ledger: u32,
    pub status: MilestoneStatus,
    pub note: String,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    PaymentToken,
    NextMilestoneId,
    TotalMilestones,
    TotalLocked,
    TotalReleased,
    Milestone(u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidAmount = 4,
    InvalidDueLedger = 5,
    MilestoneNotFound = 6,
    MilestoneNotPending = 7,
    MilestoneNotDisputed = 8,
    CounterOverflow = 9,
    AmountOverflow = 10,
    InsufficientLockedAmount = 11,
}

#[contractimpl]
impl FreelanceEscrowContract {
    pub fn initialize(env: Env, admin: Address, payment_token: Address) {
        if env.storage().persistent().has(&DataKey::Admin) {
            panic_with_error!(&env, Error::AlreadyInitialized);
        }

        admin.require_auth();

        env.storage().persistent().set(&DataKey::Admin, &admin);
        env.storage()
            .persistent()
            .set(&DataKey::PaymentToken, &payment_token);
        env.storage()
            .persistent()
            .set(&DataKey::NextMilestoneId, &1u32);
        env.storage()
            .persistent()
            .set(&DataKey::TotalMilestones, &0u32);
        env.storage()
            .persistent()
            .set(&DataKey::TotalLocked, &0i128);
        env.storage()
            .persistent()
            .set(&DataKey::TotalReleased, &0i128);
    }

    pub fn get_admin(env: Env) -> Address {
        Self::read_admin(&env)
    }

    pub fn get_payment_token(env: Env) -> Address {
        Self::read_payment_token(&env)
    }

    pub fn update_admin(env: Env, new_admin: Address) {
        let admin = Self::read_admin(&env);
        admin.require_auth();

        env.storage().persistent().set(&DataKey::Admin, &new_admin);
    }

    pub fn create_milestone(
        env: Env,
        client: Address,
        freelancer: Address,
        title: String,
        amount: i128,
        due_ledger: u32,
    ) -> u32 {
        client.require_auth();

        if amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let created_at = env.ledger().sequence();

        if due_ledger <= created_at {
            panic_with_error!(&env, Error::InvalidDueLedger);
        }

        let payment_token = Self::read_payment_token(&env);
        let contract_address = env.current_contract_address();

        let token_client = token::Client::new(&env, &payment_token);
        token_client.transfer(&client, &contract_address, &amount);

        let milestone_id = Self::read_next_milestone_id(&env);

        if milestone_id == u32::MAX {
            panic_with_error!(&env, Error::CounterOverflow);
        }

        let milestone = Milestone {
            id: milestone_id,
            client,
            freelancer,
            title,
            amount,
            created_at,
            due_ledger,
            status: MilestoneStatus::Pending,
            note: String::from_str(&env, ""),
        };

        env.storage()
            .persistent()
            .set(&DataKey::Milestone(milestone_id), &milestone);

        env.storage()
            .persistent()
            .set(&DataKey::NextMilestoneId, &(milestone_id + 1));

        let total_milestones = Self::read_total_milestones(&env);

        if total_milestones == u32::MAX {
            panic_with_error!(&env, Error::CounterOverflow);
        }

        env.storage()
            .persistent()
            .set(&DataKey::TotalMilestones, &(total_milestones + 1));

        Self::increase_total_locked(&env, amount);

        milestone_id
    }

    pub fn approve_milestone(env: Env, milestone_id: u32) -> Milestone {
        let mut milestone = Self::read_milestone(&env, milestone_id);

        milestone.client.require_auth();

        if milestone.status != MilestoneStatus::Pending {
            panic_with_error!(&env, Error::MilestoneNotPending);
        }

        let payment_token = Self::read_payment_token(&env);
        let contract_address = env.current_contract_address();

        let token_client = token::Client::new(&env, &payment_token);
        token_client.transfer(&contract_address, &milestone.freelancer, &milestone.amount);

        milestone.status = MilestoneStatus::Released;
        milestone.note = String::from_str(&env, "Client approved milestone");

        env.storage()
            .persistent()
            .set(&DataKey::Milestone(milestone_id), &milestone);

        Self::decrease_total_locked(&env, milestone.amount);
        Self::increase_total_released(&env, milestone.amount);

        milestone
    }

    pub fn cancel_milestone(env: Env, milestone_id: u32, reason: String) -> Milestone {
        let mut milestone = Self::read_milestone(&env, milestone_id);

        milestone.client.require_auth();

        if milestone.status != MilestoneStatus::Pending {
            panic_with_error!(&env, Error::MilestoneNotPending);
        }

        let payment_token = Self::read_payment_token(&env);
        let contract_address = env.current_contract_address();

        let token_client = token::Client::new(&env, &payment_token);
        token_client.transfer(&contract_address, &milestone.client, &milestone.amount);

        milestone.status = MilestoneStatus::Cancelled;
        milestone.note = reason;

        env.storage()
            .persistent()
            .set(&DataKey::Milestone(milestone_id), &milestone);

        Self::decrease_total_locked(&env, milestone.amount);

        milestone
    }

    pub fn open_dispute(
        env: Env,
        caller: Address,
        milestone_id: u32,
        reason: String,
    ) -> Milestone {
        caller.require_auth();

        let mut milestone = Self::read_milestone(&env, milestone_id);

        if milestone.status != MilestoneStatus::Pending {
            panic_with_error!(&env, Error::MilestoneNotPending);
        }

        if caller != milestone.client && caller != milestone.freelancer {
            panic_with_error!(&env, Error::Unauthorized);
        }

        milestone.status = MilestoneStatus::Disputed;
        milestone.note = reason;

        env.storage()
            .persistent()
            .set(&DataKey::Milestone(milestone_id), &milestone);

        milestone
    }

    pub fn resolve_dispute(
        env: Env,
        milestone_id: u32,
        release_to_freelancer: bool,
        note: String,
    ) -> Milestone {
        let admin = Self::read_admin(&env);
        admin.require_auth();

        let mut milestone = Self::read_milestone(&env, milestone_id);

        if milestone.status != MilestoneStatus::Disputed {
            panic_with_error!(&env, Error::MilestoneNotDisputed);
        }

        let payment_token = Self::read_payment_token(&env);
        let contract_address = env.current_contract_address();

        let token_client = token::Client::new(&env, &payment_token);

        if release_to_freelancer {
            token_client.transfer(&contract_address, &milestone.freelancer, &milestone.amount);
            Self::increase_total_released(&env, milestone.amount);
        } else {
            token_client.transfer(&contract_address, &milestone.client, &milestone.amount);
        }

        milestone.status = MilestoneStatus::Resolved;
        milestone.note = note;

        env.storage()
            .persistent()
            .set(&DataKey::Milestone(milestone_id), &milestone);

        Self::decrease_total_locked(&env, milestone.amount);

        milestone
    }

    pub fn get_milestone(env: Env, milestone_id: u32) -> Milestone {
        Self::read_milestone(&env, milestone_id)
    }

    pub fn get_total_milestones(env: Env) -> u32 {
        Self::read_total_milestones(&env)
    }

    pub fn get_total_locked(env: Env) -> i128 {
        Self::read_total_locked(&env)
    }

    pub fn get_total_released(env: Env) -> i128 {
        Self::read_total_released(&env)
    }
}

impl FreelanceEscrowContract {
    fn read_admin(env: &Env) -> Address {
        match env.storage().persistent().get(&DataKey::Admin) {
            Some(admin) => admin,
            None => panic_with_error!(env, Error::NotInitialized),
        }
    }

    fn read_payment_token(env: &Env) -> Address {
        match env.storage().persistent().get(&DataKey::PaymentToken) {
            Some(token) => token,
            None => panic_with_error!(env, Error::NotInitialized),
        }
    }

    fn read_next_milestone_id(env: &Env) -> u32 {
        match env.storage().persistent().get(&DataKey::NextMilestoneId) {
            Some(id) => id,
            None => panic_with_error!(env, Error::NotInitialized),
        }
    }

    fn read_total_milestones(env: &Env) -> u32 {
        match env.storage().persistent().get(&DataKey::TotalMilestones) {
            Some(total) => total,
            None => 0u32,
        }
    }

    fn read_total_locked(env: &Env) -> i128 {
        match env.storage().persistent().get(&DataKey::TotalLocked) {
            Some(total) => total,
            None => 0i128,
        }
    }

    fn read_total_released(env: &Env) -> i128 {
        match env.storage().persistent().get(&DataKey::TotalReleased) {
            Some(total) => total,
            None => 0i128,
        }
    }

    fn read_milestone(env: &Env, milestone_id: u32) -> Milestone {
        match env.storage().persistent().get(&DataKey::Milestone(milestone_id)) {
            Some(milestone) => milestone,
            None => panic_with_error!(env, Error::MilestoneNotFound),
        }
    }

    fn increase_total_locked(env: &Env, amount: i128) {
        let current = Self::read_total_locked(env);

        match current.checked_add(amount) {
            Some(next) => env.storage().persistent().set(&DataKey::TotalLocked, &next),
            None => panic_with_error!(env, Error::AmountOverflow),
        }
    }

    fn decrease_total_locked(env: &Env, amount: i128) {
        let current = Self::read_total_locked(env);

        if current < amount {
            panic_with_error!(env, Error::InsufficientLockedAmount);
        }

        env.storage()
            .persistent()
            .set(&DataKey::TotalLocked, &(current - amount));
    }

    fn increase_total_released(env: &Env, amount: i128) {
        let current = Self::read_total_released(env);

        match current.checked_add(amount) {
            Some(next) => env.storage().persistent().set(&DataKey::TotalReleased, &next),
            None => panic_with_error!(env, Error::AmountOverflow),
        }
    }
}