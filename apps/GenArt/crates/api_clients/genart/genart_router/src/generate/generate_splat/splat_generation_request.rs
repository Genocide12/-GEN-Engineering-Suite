use crate::api::router_provider::RouterProvider;
use crate::client::router_client::RouterClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_splat::generate_splat_response::GenerateSplatResponse;
use crate::generate::generate_splat::providers::genart::marble_1p0::cost::GenArtMarble1p0CostState;
use crate::generate::generate_splat::providers::genart::marble_1p0::request::GenArtMarble1p0RequestState;
use crate::generate::generate_splat::providers::genart::marble_1p0_draft::cost::GenArtMarble1p0DraftCostState;
use crate::generate::generate_splat::providers::genart::marble_1p0_draft::request::GenArtMarble1p0DraftRequestState;
use crate::generate::generate_splat::providers::genart::marble_1p1::cost::GenArtMarble1p1CostState;
use crate::generate::generate_splat::providers::genart::marble_1p1::request::GenArtMarble1p1RequestState;
use crate::generate::generate_splat::providers::genart::marble_1p1_plus::cost::GenArtMarble1p1PlusCostState;
use crate::generate::generate_splat::providers::genart::marble_1p1_plus::request::GenArtMarble1p1PlusRequestState;
use crate::generate::generate_splat::providers::genart::triposplat::cost::GenArtTripoSplatCostState;
use crate::generate::generate_splat::providers::genart::triposplat::request::GenArtTripoSplatRequestState;
use crate::generate::generate_splat::providers::fal::triposplat::cost::FalTripoSplatCostState;
use crate::generate::generate_splat::providers::fal::triposplat::request::FalTripoSplatRequestState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p0::cost::WorldLabsMarble1p0CostState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p0::request::WorldLabsMarble1p0RequestState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p0_draft::cost::WorldLabsMarble1p0DraftModelCostState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p0_draft::request::WorldLabsMarble1p0DraftModelRequestState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p1::cost::WorldLabsMarble1p1CostState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p1::request::WorldLabsMarble1p1RequestState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p1_plus::cost::WorldLabsMarble1p1PlusCostState;
use crate::generate::generate_splat::providers::worldlabs::marble_1p1_plus::request::WorldLabsMarble1p1PlusRequestState;
use crate::generate::generate_splat::splat_generation_cost_estimate::SplatGenerationCostEstimate;

#[derive(Clone, Debug)]
pub enum SplatGenerationRequest {
  GenArtMarble1p0(GenArtMarble1p0RequestState),
  GenArtMarble1p0Draft(GenArtMarble1p0DraftRequestState),
  GenArtMarble1p1(GenArtMarble1p1RequestState),
  GenArtMarble1p1Plus(GenArtMarble1p1PlusRequestState),
  GenArtTripoSplat(GenArtTripoSplatRequestState),
  FalTripoSplat(FalTripoSplatRequestState),
  WorldLabsMarble1p0(WorldLabsMarble1p0RequestState),
  WorldLabsMarble1p0Draft(WorldLabsMarble1p0DraftModelRequestState),
  WorldLabsMarble1p1(WorldLabsMarble1p1RequestState),
  WorldLabsMarble1p1Plus(WorldLabsMarble1p1PlusRequestState),
}

impl SplatGenerationRequest {

  pub fn get_provider(&self) -> RouterProvider {
    match self {
      Self::GenArtMarble1p0(_) => RouterProvider::GenArt,
      Self::GenArtMarble1p0Draft(_) => RouterProvider::GenArt,
      Self::GenArtMarble1p1(_) => RouterProvider::GenArt,
      Self::GenArtMarble1p1Plus(_) => RouterProvider::GenArt,
      Self::GenArtTripoSplat(_) => RouterProvider::GenArt,
      Self::FalTripoSplat(_) => RouterProvider::Fal,
      Self::WorldLabsMarble1p0(_) => RouterProvider::WorldLabs,
      Self::WorldLabsMarble1p0Draft(_) => RouterProvider::WorldLabs,
      Self::WorldLabsMarble1p1(_) => RouterProvider::WorldLabs,
      Self::WorldLabsMarble1p1Plus(_) => RouterProvider::WorldLabs,
    }
  }

  /// Return a cost estimate to fulfill the request.
  pub fn estimate_cost(&self) -> Result<SplatGenerationCostEstimate, GenArtRouterError> {
    match self {
      SplatGenerationRequest::GenArtMarble1p0(request) => Ok(GenArtMarble1p0CostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::GenArtMarble1p0Draft(request) => Ok(GenArtMarble1p0DraftCostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::GenArtMarble1p1(request) => Ok(GenArtMarble1p1CostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::GenArtMarble1p1Plus(request) => Ok(GenArtMarble1p1PlusCostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::GenArtTripoSplat(request) => Ok(GenArtTripoSplatCostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::FalTripoSplat(request) => Ok(FalTripoSplatCostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::WorldLabsMarble1p0(request) => Ok(WorldLabsMarble1p0CostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::WorldLabsMarble1p0Draft(request) => Ok(WorldLabsMarble1p0DraftModelCostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::WorldLabsMarble1p1(request) => Ok(WorldLabsMarble1p1CostState::from_request(request).estimate_cost()),
      SplatGenerationRequest::WorldLabsMarble1p1Plus(request) => Ok(WorldLabsMarble1p1PlusCostState::from_request(request).estimate_cost()),
    }
  }

  /// Send the splat generation request
  /// If successful, returns the job IDs.
  pub async fn send_request(&self, client: &RouterClient) -> Result<GenerateSplatResponse, GenArtRouterError> {
    match self {
      SplatGenerationRequest::GenArtMarble1p0(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::GenArtMarble1p0Draft(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::GenArtMarble1p1(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::GenArtMarble1p1Plus(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::GenArtTripoSplat(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::FalTripoSplat(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::WorldLabsMarble1p0(request) => {
        let client_ref = client.get_worldlabs_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::WorldLabsMarble1p0Draft(request) => {
        let client_ref = client.get_worldlabs_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::WorldLabsMarble1p1(request) => {
        let client_ref = client.get_worldlabs_client_ref()?;
        request.send(client_ref).await
      },
      SplatGenerationRequest::WorldLabsMarble1p1Plus(request) => {
        let client_ref = client.get_worldlabs_client_ref()?;
        request.send(client_ref).await
      },
    }
  }
}
