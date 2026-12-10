use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_image_cost_and_generate_request::OmniGenImageCostAndGenerateRequest;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_image::generate_image_response::GenerateImageResponse;
use crate::generate::generate_image::providers::genart::request_common::send_genart_omni_image_request;

#[derive(Clone, Debug)]
pub struct GenArtSeedream5p0ProUltraRequestState {
  pub request: OmniGenImageCostAndGenerateRequest,
}

impl GenArtSeedream5p0ProUltraRequestState {
  pub async fn send(&self, client: &RouterGenArtClient) -> Result<GenerateImageResponse, GenArtRouterError> {
    send_genart_omni_image_request(&self.request, client).await
  }
}
