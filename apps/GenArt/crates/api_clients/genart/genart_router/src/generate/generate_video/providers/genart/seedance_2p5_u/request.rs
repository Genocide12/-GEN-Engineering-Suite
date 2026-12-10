use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_video_cost_and_generate_request::OmniGenVideoCostAndGenerateRequest;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_response::GenerateVideoResponse;
use crate::generate::generate_video::providers::genart::request_common::send_genart_omni_video_request;

#[derive(Clone, Debug)]
pub struct GenArtSeedance2p5UltraRequestState {
  pub request: OmniGenVideoCostAndGenerateRequest,

  /// Calculation-only: total seconds of reference video input, billed on top
  /// of the output duration when reference videos are attached. Not part of
  /// the omni request wire shape.
  pub total_input_seconds: Option<u16>,
}

impl GenArtSeedance2p5UltraRequestState {
  pub async fn send(&self, client: &RouterGenArtClient) -> Result<GenerateVideoResponse, GenArtRouterError> {
    send_genart_omni_video_request(&self.request, client).await
  }
}
