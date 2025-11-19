#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Mark attendance for an address
    pub fn mark_attendance(env: Env, address: Address) {
        let key = symbol_short!("attend");
        let mut attendance_map: Map<Address, bool> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        attendance_map.set(address.clone(), true);
        env.storage().instance().set(&key, &attendance_map);
    }

    // Check if an address has marked attendance
    pub fn check_attendance(env: Env, address: Address) -> bool {
        let key = symbol_short!("attend");
        let attendance_map: Map<Address, bool> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        attendance_map.get(address).unwrap_or(false)
    }
}
