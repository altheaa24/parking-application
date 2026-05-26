#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};

// Storage keys for contract management and user parameters
const ADMIN: Symbol = symbol_short!("ADMIN");
const IS_ACTIVE: Symbol = symbol_short!("ACTIVE");

#[contract]
pub struct ParkingContract;

#[contractimpl]
impl ParkingContract {
    /// Initializes the contract by setting up the administrative identity and starting state.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN) {
            panic!("Contract is already initialized");
        }
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&IS_ACTIVE, &true);
    }

    /// Records a driver's arrival time on the blockchain. 
    /// This provides a transparent, immutable stamp that prevents manual gate operator tampering.
    pub fn enter_parking(env: Env, driver: Address) {
        // Assert that the contract has not been deactivated by management
        let active: bool = env.storage().instance().get(&IS_ACTIVE).unwrap_or(false);
        if !active {
            panic!("Parking network is currently offline");
        }

        // Authenticate the driver's cryptographic signature
        driver.require_auth();

        // Extract the current immutable consensus timestamp from the ledger state
        let current_time = env.ledger().timestamp();

        // Save the vehicle timestamp tied to the specific public address using persistent ledger space
        env.storage().persistent().set(&driver, &current_time);
    }

    /// Fetches the logged entry timestamp for verification by physical gate readers at the exit terminal.
    pub fn get_entry_time(env: Env, driver: Address) -> u64 {
        env.storage().persistent().get(&driver).unwrap_or(0)
    }

    /// Emergency toggle to manage operational connectivity of physical gate nodes.
    pub fn set_active(env: Env, admin: Address, status: bool) {
        let saved_admin: Address = env.storage().instance().get(&ADMIN).expect("Not initialized");
        admin.require_auth();
        if admin != saved_admin {
            panic!("Unauthorized access control change");
        }
        env.storage().instance().set(&IS_ACTIVE, &status);
    }
}