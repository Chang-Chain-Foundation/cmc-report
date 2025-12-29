use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::services::CirculatingSupplyService;

#[derive(Debug, Serialize)]
pub struct CirculatingSupplyResponse {
    pub circulating_supply_wei: String,
    pub circulating_supply_decimal: String,
    pub max_supply_wei: String,
    pub excluded_addresses: Vec<String>,
    pub total_excluded_wei: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub async fn circulating_supply(config: web::Data<AppConfig>) -> impl Responder {
    let service = match CirculatingSupplyService::new(&config.rpc_url) {
        Ok(s) => s,
        Err(e) => {
            log::error!("Failed to create service: {}", e);
            return HttpResponse::InternalServerError().body(format!("Error: {}", e));
        }
    };

    match service
        .calculate_circulating_supply(config.max_supply_wei, &config.excluded_addresses)
        .await
    {
        Ok(circulating_supply) => {
            let decimal_value = format_wei_to_decimal(circulating_supply);
            HttpResponse::Ok()
                .content_type("text/plain")
                .body(decimal_value)
        }
        Err(e) => {
            log::error!("Failed to calculate circulating supply: {}", e);
            HttpResponse::InternalServerError().body(format!("Error: {}", e))
        }
    }
}

fn format_wei_to_decimal(wei: ethers::types::U256) -> String {
    let divisor = ethers::types::U256::from(10u64).pow(18u64.into());
    let whole = wei / divisor;
    let remainder = wei % divisor;

    if remainder.is_zero() {
        format!("{}", whole)
    } else {
        // แปลง remainder เป็นทศนิยม 6 ตำแหน่ง
        let divisor_6_decimals = ethers::types::U256::from(10u64).pow(12u64.into());
        let decimal_6 = remainder / divisor_6_decimals;
        format!("{}.{:06}", whole, decimal_6)
    }
}
