use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_video_cost_and_generate_request::OmniGenVideoCostAndGenerateRequest;
use genart_client::endpoints::omni_gen::generate::video::omni_gen_video::omni_gen_video_generate;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::provider_error::ProviderError;
use crate::generate::generate_video::generate_video_response::{
  GenArtVideoResponsePayload, GenerateVideoResponse,
};

/// Send a video generation request to the GenArt omni-gen endpoint.
/// All GenArt model request states delegate to this function.
pub async fn send_genart_omni_video_request(
  request: &OmniGenVideoCostAndGenerateRequest,
  client: &RouterGenArtClient,
) -> Result<GenerateVideoResponse, GenArtRouterError> {
  let response = omni_gen_video_generate(
    &client.api_host,
    Some(&client.credentials),
    request.clone(),
  )
    .await
    .map_err(|err| GenArtRouterError::Provider(ProviderError::Storyteller(err)))?;

  Ok(GenerateVideoResponse::GenArt(GenArtVideoResponsePayload {
    inference_job_token: response.inference_job_token.clone(),
    all_inference_job_tokens: vec![response.inference_job_token],
  }))
}
