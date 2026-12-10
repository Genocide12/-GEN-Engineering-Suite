use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_mesh_cost_and_generate_request::OmniGenMeshCostAndGenerateRequest;
use genart_client::endpoints::omni_gen::generate::mesh::omni_gen_mesh::omni_gen_mesh_generate;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::provider_error::ProviderError;
use crate::generate::generate_mesh::generate_mesh_response::{
  GenArtMeshResponsePayload, GenerateMeshResponse,
};

/// Send a mesh generation request to the GenArt omni-gen endpoint.
/// All GenArt model request states delegate to this function.
pub async fn send_genart_omni_mesh_request(
  request: &OmniGenMeshCostAndGenerateRequest,
  client: &RouterGenArtClient,
) -> Result<GenerateMeshResponse, GenArtRouterError> {
  let response = omni_gen_mesh_generate(
    &client.api_host,
    Some(&client.credentials),
    request.clone(),
  )
    .await
    .map_err(|err| GenArtRouterError::Provider(ProviderError::Storyteller(err)))?;

  Ok(GenerateMeshResponse::GenArt(GenArtMeshResponsePayload {
    inference_job_token: response.inference_job_token,
    all_inference_job_tokens: response.all_job_tokens,
  }))
}
