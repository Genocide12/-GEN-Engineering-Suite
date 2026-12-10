use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::provider_error::ProviderError;
use crate::generate::generate_splat::plan::genart::plan_generate_splat_genart_marble_0p1_mini::PlanGenArtMarble0p1Mini;
use crate::generate::generate_splat::generate_splat_response::{
  GenArtSplatResponsePayload, GenerateSplatResponse,
};
use genart_api_defs::generate::splat::generate_worldlabs_marble_0p1_mini_splat::GenerateWorldlabsMarble0p1MiniSplatRequest;
use genart_client::endpoints::generate::splat::generate_worldlabs_marble_0p1_mini_splat::generate_worldlabs_marble_0p1_mini_splat;

pub async fn execute_genart_marble_0p1_mini(
  plan: &PlanGenArtMarble0p1Mini,
  genart_client: &RouterGenArtClient,
) -> Result<GenerateSplatResponse, GenArtRouterError> {
  let request = GenerateWorldlabsMarble0p1MiniSplatRequest {
    uuid_idempotency_token: plan.idempotency_token.clone(),
    image_media_file_token: plan.reference_image.clone(),
    prompt: plan.prompt.clone(),
  };

  let response = generate_worldlabs_marble_0p1_mini_splat(
    &genart_client.api_host,
    Some(&genart_client.credentials),
    request,
  )
    .await
    .map_err(|err| GenArtRouterError::Provider(ProviderError::Storyteller(err)))?;

  Ok(GenerateSplatResponse::GenArt(GenArtSplatResponsePayload {
    inference_job_token: response.inference_job_token.clone(),
    all_inference_job_tokens: vec![response.inference_job_token],
  }))
}
