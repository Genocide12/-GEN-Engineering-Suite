use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_image_cost_and_generate_request::OmniGenImageCostAndGenerateRequest;
use genart_client::endpoints::omni_gen::generate::image::omni_gen_image::omni_gen_image_generate;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::provider_error::ProviderError;
use crate::generate::generate_image::generate_image_response::{
  GenArtImageResponsePayload, GenerateImageResponse,
};

/// Send an image generation request to the GenArt omni-gen image endpoint.
/// All GenArt model request states delegate to this function.
pub async fn send_genart_omni_image_request(
  request: &OmniGenImageCostAndGenerateRequest,
  client: &RouterGenArtClient,
) -> Result<GenerateImageResponse, GenArtRouterError> {
  let response = omni_gen_image_generate(
    &client.api_host,
    Some(&client.credentials),
    request.clone(),
  )
    .await
    .map_err(|err| GenArtRouterError::Provider(ProviderError::Storyteller(err)))?;

  Ok(GenerateImageResponse::GenArt(GenArtImageResponsePayload {
    inference_job_token: response.inference_job_token,
  }))
}
