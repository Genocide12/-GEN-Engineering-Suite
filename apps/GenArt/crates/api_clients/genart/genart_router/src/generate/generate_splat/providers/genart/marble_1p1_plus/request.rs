use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_splat_cost_and_generate_request::OmniGenSplatCostAndGenerateRequest;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_splat::generate_splat_response::GenerateSplatResponse;
use crate::generate::generate_splat::providers::genart::request_common::send_genart_omni_splat_request;

#[derive(Clone, Debug)]
pub struct GenArtMarble1p1PlusRequestState {
  pub request: OmniGenSplatCostAndGenerateRequest,
}

impl GenArtMarble1p1PlusRequestState {
  pub async fn send(&self, client: &RouterGenArtClient) -> Result<GenerateSplatResponse, GenArtRouterError> {
    send_genart_omni_splat_request(&self.request, client).await
  }
}
