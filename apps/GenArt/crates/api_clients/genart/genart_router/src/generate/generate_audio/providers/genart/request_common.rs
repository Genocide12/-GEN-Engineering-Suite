use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_audio_cost_and_generate_request::OmniGenAudioCostAndGenerateRequest;
use genart_client::endpoints::omni_gen::generate::audio::omni_gen_audio::omni_gen_audio_generate;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::provider_error::ProviderError;
use crate::generate::generate_audio::generate_audio_response::{
  GenArtAudioResponsePayload, GenerateAudioResponse,
};

/// Send an audio generation request to the GenArt omni-gen endpoint.
/// All GenArt model request states delegate to this function.
pub async fn send_genart_omni_audio_request(
  request: &OmniGenAudioCostAndGenerateRequest,
  client: &RouterGenArtClient,
) -> Result<GenerateAudioResponse, GenArtRouterError> {
  let response = omni_gen_audio_generate(
    &client.api_host,
    Some(&client.credentials),
    request.clone(),
  )
    .await
    .map_err(|err| GenArtRouterError::Provider(ProviderError::Storyteller(err)))?;

  Ok(GenerateAudioResponse::GenArt(GenArtAudioResponsePayload {
    inference_job_token: response.inference_job_token.clone(),
    all_inference_job_tokens: vec![response.inference_job_token],
  }))
}
