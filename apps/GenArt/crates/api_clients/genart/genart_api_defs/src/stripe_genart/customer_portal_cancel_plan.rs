use serde_derive::{Deserialize, Serialize};
use utoipa::ToSchema;

pub const CUSTOMER_PORTAL_CANCEL_PLAN_URL_PATH: &str = "/v1/stripe_genart/portal/cancel_plan";

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCustomerPortalCancelPlanRequest {
  // TODO: Not sure if this is needed
  pub portal_config_id: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCustomerPortalCancelPlanResponse {
  pub success: bool,
  pub stripe_portal_url: String,
}

