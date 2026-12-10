use enums::common::genart_credits_pack_slug::GenArtCreditsPackSlug;
use serde_derive::{Deserialize, Serialize};
use utoipa::ToSchema;

pub const CREATE_CREDITS_PACK_CHECKOUT_URL_PATH: &str = "/v1/stripe_genart/checkout/credits_pack";

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCreateCreditsPackCheckoutRequest {
  pub credits_pack: Option<GenArtCreditsPackSlug>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StripeGenArtCreateCreditsPackCheckoutResponse {
  pub success: bool,
  pub stripe_checkout_redirect_url: String,
}

