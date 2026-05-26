#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_1_happy_path_entry() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let driver = Address::generate(&env);

    let contract_id = env.register_contract(None, ParkingContract);
    let client = ParkingContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    let test_timestamp = 1774886400; // Mock year 2026 milestone
    env.ledger().with_mut(|ledger| {
        ledger.timestamp = test_timestamp;
    });

    client.enter_parking(&driver);

    assert_eq!(client.get_entry_time(&driver), test_timestamp);
}

#[test]
#[should_panic(expected = "Parking network is currently offline")]
fn test_2_edge_case_inactive_contract() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let driver = Address::generate(&env);

    let contract_id = env.register_contract(None, ParkingContract);
    let client = ParkingContractClient::new(&env, &contract_id);

    client.initialize(&admin);
    client.set_active(&admin, &false);

    // This must panic because the admin turned off the network pipeline
    client.enter_parking(&driver);
}

#[test]
fn test_3_state_verification_updates() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let driver_a = Address::generate(&env);
    let driver_b = Address::generate(&env);

    let contract_id = env.register_contract(None, ParkingContract);
    let client = ParkingContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    env.ledger().with_mut(|ledger| { ledger.timestamp = 5000; });
    client.enter_parking(&driver_a);

    env.ledger().with_mut(|ledger| { ledger.timestamp = 9999; });
    client.enter_parking(&driver_b);

    // Verify isolated account maps match perfectly
    assert_eq!(client.get_entry_time(&driver_a), 5000);
    assert_eq!(client.get_entry_time(&driver_b), 9999);
}

#[test]
#[should_panic(expected = "Contract is already initialized")]
fn test_4_prevent_duplicate_initialization() {
    let env = Env::default();
    env.mock_all_auths();

    let admin_1 = Address::generate(&env);
    let admin_2 = Address::generate(&env);

    let contract_id = env.register_contract(None, ParkingContract);
    let client = ParkingContractClient::new(&env, &contract_id);

    client.initialize(&admin_1);
    // Double invocations must hit our custom runtime catch block
    client.initialize(&admin_2);
}

#[test]
#[should_panic(expected = "Unauthorized access control change")]
fn test_5_unauthorized_toggle_status() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let non_admin = Address::generate(&env);

    let contract_id = env.register_contract(None, ParkingContract);
    let client = ParkingContractClient::new(&env, &contract_id);

    client.initialize(&admin);
    
    // This must fail because a malicious non-admin identity tries to lock the system down
    client.set_active(&non_admin, &false);
}