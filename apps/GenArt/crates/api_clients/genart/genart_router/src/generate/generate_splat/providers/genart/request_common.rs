use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_splat_cost_and_generate_request::OmniGenSplatCostAndGenerateRequest;
use genart_client::endpoints::omni_gen::generate::splat::omni_gen_splat::omni_gen_splat_generate;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::provider_error::ProviderError;
use crate::generate::generate_splat::generate_splat_response::{
  GenArtSplatResponsePayload, GenerateSplatResponse,
};

/// Send a splat generation request to the GenArt omni-gen endpoint.
/// All GenArt model request states delegate to this function.
pub async fn send_genart_omni_splat_request(
  request: &OmniGenSplatCostAndGenerateRequest,
  client: &RouterGenArtClient,
) -> Result<GenerateSplatResponse, GenArtRouterError> {
  let response = omni_gen_splat_generate(
    &client.api_host,
    Some(&client.credentials),
    request.clone(),
  )
    .await
    .map_err(|err| GenArtRouterError::Provider(ProviderError::Storyteller(err)))?;

  Ok(GenerateSplatResponse::GenArt(GenArtSplatResponsePayload {
    inference_job_token: response.inference_job_token,
    all_inference_job_tokens: response.all_job_tokens,
  }))
}
