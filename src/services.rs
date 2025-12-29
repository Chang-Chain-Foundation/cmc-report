use ethers::providers::{Http, Middleware, Provider};
use ethers::types::{Address, U256};
use std::sync::Arc;

pub struct CirculatingSupplyService {
    provider: Arc<Provider<Http>>,
}

impl CirculatingSupplyService {
    pub fn new(rpc_url: &str) -> Result<Self, String> {
        let provider = Provider::<Http>::try_from(rpc_url)
            .map_err(|e| format!("Failed to create provider: {}", e))?;

        Ok(Self {
            provider: Arc::new(provider),
        })
    }

    pub async fn calculate_circulating_supply(
        &self,
        max_supply: U256,
        excluded_addresses: &[Address],
    ) -> Result<U256, String> {
        let mut total_excluded = U256::zero();

        for address in excluded_addresses {
            let balance = self
                .provider
                .get_balance(*address, None)
                .await
                .map_err(|e| format!("Failed to get balance for {}: {}", address, e))?;

            log::info!("Address {} balance: {}", address, balance);
            total_excluded += balance;
        }

        if total_excluded > max_supply {
            return Err("Total excluded balance exceeds max supply".to_string());
        }

        let circulating_supply = max_supply - total_excluded;

        log::info!("Max Supply: {}", max_supply);
        log::info!("Total Excluded: {}", total_excluded);
        log::info!("Circulating Supply: {}", circulating_supply);

        Ok(circulating_supply)
    }
}
