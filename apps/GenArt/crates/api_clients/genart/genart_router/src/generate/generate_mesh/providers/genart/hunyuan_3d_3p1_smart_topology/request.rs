use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_mesh_cost_and_generate_request::OmniGenMeshCostAndGenerateRequest;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_mesh::generate_mesh_response::GenerateMeshResponse;
use crate::generate::generate_mesh::providers::genart::request_common::send_genart_omni_mesh_request;

#[derive(Clone, Debug)]
pub struct GenArtHunyuan3d3p1SmartTopologyRequestState {
  pub request: OmniGenMeshCostAndGenerateRequest,
}

impl GenArtHunyuan3d3p1SmartTopologyRequestState {
  pub async fn send(&self, client: &RouterGenArtClient) -> Result<GenerateMeshResponse, GenArtRouterError> {
    send_genart_omni_mesh_request(&self.request, client).await
  }
}
