use serde_derive::{Deserialize, Serialize};
use utoipa::ToSchema;

pub const CUSTOMER_PORTAL_MANAGE_PLAN_URL_PATH: &str = "/v1/stripe_genart/portal/manage_plan";

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCustomerPortalManagePlanRequest {
  // TODO: Not sure if this is needed
  pub portal_config_id: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCustomerPortalManagePlanResponse {
  pub success: bool,
  pub stripe_portal_url: String,
}

