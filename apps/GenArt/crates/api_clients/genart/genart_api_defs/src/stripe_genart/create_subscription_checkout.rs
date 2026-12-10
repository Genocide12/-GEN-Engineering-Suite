use enums::common::genart_subscription_slug::GenArtSubscriptionSlug;
use serde_derive::{Deserialize, Serialize};
use utoipa::ToSchema;

pub const CREATE_SUBSCRIPTION_CHECKOUT_URL_PATH: &str = "/v1/stripe_genart/checkout/subscription";

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCreateSubscriptionCheckoutRequest {
  /// The (non-Stripe) internal identifier for the product or subscription.
  /// This will be translated into a Stripe identifier.
  pub plan: Option<GenArtSubscriptionSlug>,

  pub cadence: Option<PlanBillingCadence>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Copy, Clone)]
pub enum PlanBillingCadence {
  #[serde(rename = "monthly")]
  Monthly,

  #[serde(rename = "yearly")]
  Yearly,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCreateSubscriptionCheckoutResponse {
  pub success: bool,
  pub stripe_checkout_redirect_url: String,
}

