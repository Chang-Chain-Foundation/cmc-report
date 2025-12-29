use ethers::types::{Address, U256};
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub rpc_url: String,
    pub max_supply_wei: U256,
    pub excluded_addresses: Vec<Address>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let rpc_url = std::env::var("RPC_URL")
            .map_err(|_| "RPC_URL not set in environment".to_string())?;

        let max_supply_str = std::env::var("MAX_SUPPLY_WEI")
            .map_err(|_| "MAX_SUPPLY_WEI not set in environment".to_string())?;

        let max_supply_wei = U256::from_dec_str(&max_supply_str)
            .map_err(|e| format!("Invalid MAX_SUPPLY_WEI: {}", e))?;

        let excluded_addresses_str = std::env::var("EXCLUDED_ADDRESSES")
            .unwrap_or_default();

        let excluded_addresses: Result<Vec<Address>, _> = excluded_addresses_str
            .split(',')
            .filter(|s| !s.trim().is_empty())
            .map(|addr| Address::from_str(addr.trim()))
            .collect();

        let excluded_addresses = excluded_addresses
            .map_err(|e| format!("Invalid address in EXCLUDED_ADDRESSES: {}", e))?;

        Ok(Self {
            rpc_url,
            max_supply_wei,
            excluded_addresses,
        })
    }
}
